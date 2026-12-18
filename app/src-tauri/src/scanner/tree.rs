use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use crate::models::{
    BigFolderEntry, Category, Item, ItemFlags, ItemsFilter, ItemsPage, Project, RuleGroup, Safety,
    SafetyBreakdown, ScanSummary, TreeNodeDto,
};

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub id: u64,
    pub parent_id: Option<usize>,
    pub children: Vec<usize>,
    pub depth: usize,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub size_on_disk: u64,
    pub file_count: u64,
    pub modified: i64,
    pub safety: Safety,
    pub category: Category,
    pub flags: ItemFlags,
}

#[derive(Debug)]
pub struct ScanResult {
    pub summary: ScanSummary,
    pub nodes: Vec<TreeNode>,
    pub root_ids: Vec<usize>,
    pub items: Vec<Item>,
    pub items_by_id: HashMap<u64, usize>,
    pub rule_groups: Vec<RuleGroup>,
    pub projects: Mutex<Vec<Project>>,
    pub git_checked: AtomicBool,
}

impl ScanResult {
    pub fn get_tree_children(&self, node_id: Option<u64>) -> Vec<TreeNodeDto> {
        let indices: &[usize] = match node_id {
            None => &self.root_ids,
            Some(id) => match self.nodes.iter().position(|n| n.id == id) {
                Some(idx) => &self.nodes[idx].children,
                None => return Vec::new(),
            },
        };

        let mut list: Vec<TreeNodeDto> = indices
            .iter()
            .filter_map(|&idx| self.nodes.get(idx))
            .map(|node| TreeNodeDto {
                id: node.id,
                parent_id: node.parent_id.and_then(|p| self.nodes.get(p).map(|pn| pn.id)),
                name: node.name.clone(),
                path: node.path.clone(),
                is_dir: node.is_dir,
                size: node.size,
                size_on_disk: node.size_on_disk,
                file_count: node.file_count,
                modified: node.modified,
                safety: node.safety,
                category: node.category,
                has_children: !node.children.is_empty(),
                flags: node.flags.clone(),
            })
            .collect();

        list.sort_by_key(|a| std::cmp::Reverse(a.size_on_disk));
        list
    }

    pub fn get_rule_groups(&self, safety: Option<Safety>) -> Vec<RuleGroup> {
        self.rule_groups
            .iter()
            .filter(|g| safety.is_none_or(|s| g.safety == s))
            .cloned()
            .collect()
    }

    pub fn query_items(
        &self,
        filter: &ItemsFilter,
        sort: Option<&str>,
        page: u64,
        page_size: u64,
    ) -> ItemsPage {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let cutoff_ms = filter
            .older_than_days
            .map(|days| now_ms - (days as i64) * 86_400_000);
        let search_lower = filter.search.as_deref().map(|s| s.to_lowercase());
        let prefix_lower = filter.path_prefix.as_deref().map(|s| s.to_lowercase());

        let mut matched: Vec<&Item> = self
            .items
            .iter()
            .filter(|item| {
                if let Some(ref rid) = filter.rule_id {
                    if item.rule_id.as_deref() != Some(rid.as_str()) {
                        return false;
                    }
                }
                if let Some(cat) = filter.category {
                    if item.category != cat {
                        return false;
                    }
                }
                if let Some(safety) = filter.safety {
                    if item.safety != safety {
                        return false;
                    }
                }
                if let Some(min_size) = filter.min_size {
                    if item.size_on_disk < min_size {
                        return false;
                    }
                }
                if let Some(cutoff) = cutoff_ms {
                    if item.modified > cutoff {
                        return false;
                    }
                }
                if let Some(ref prefix) = prefix_lower {
                    if !item.path.to_lowercase().starts_with(prefix) {
                        return false;
                    }
                }
                if let Some(ref q) = search_lower {
                    if !q.is_empty()
                        && !item.name.to_lowercase().contains(q)
                        && !item.path.to_lowercase().contains(q)
                    {
                        return false;
                    }
                }
                true
            })
            .collect();

        match sort.unwrap_or("size_desc") {
            "size_asc" => matched.sort_by_key(|a| a.size_on_disk),
            "modified_desc" => matched.sort_by_key(|a| std::cmp::Reverse(a.modified)),
            "modified_asc" => matched.sort_by_key(|a| a.modified),
            "name_asc" => matched.sort_by_key(|a| a.name.to_lowercase()),
            _ => matched.sort_by_key(|a| std::cmp::Reverse(a.size_on_disk)),
        }

        let total = matched.len() as u64;
        let ps = page_size.clamp(1, 500) as usize;
        let start = (page as usize).saturating_mul(ps);
        let items = matched.into_iter().skip(start).take(ps).cloned().collect();

        ItemsPage { items, total }
    }

    pub fn resolve_item_path(&self, item_id: u64) -> Option<PathBuf> {
        if let Some(&idx) = self.items_by_id.get(&item_id) {
            return self.items.get(idx).map(|i| PathBuf::from(&i.path));
        }
        self.nodes
            .iter()
            .find(|n| n.id == item_id)
            .map(|n| PathBuf::from(&n.path))
    }


    /// Returns a cloned `ScanResult` with cleaned items/subtrees removed.
    ///
    /// Totals are NOT rebuilt from the (partial) item list: the scan-time summary is kept and each
    /// cleaned top-level entry's bytes/files are subtracted from it, and from every ancestor folder
    /// in the tree, so the dashboard, treemap and top folders reflect the freed space.
    pub fn without_cleaned_items(&self, cleaned_ids: &HashSet<u64>) -> ScanResult {
        let node_index: HashMap<u64, usize> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id, i))
            .collect();

        struct Cleaned {
            path_lower: String,
            size: u64,
            size_on_disk: u64,
            files: u64,
            category: Category,
            node_idx: Option<usize>,
        }

        let mut cleaned: Vec<Cleaned> = Vec::with_capacity(cleaned_ids.len());
        for &id in cleaned_ids {
            let node_idx = node_index.get(&id).copied();
            let entry = if let Some(ni) = node_idx {
                // Node values are what was rolled up into ancestors and the summary.
                let n = &self.nodes[ni];
                Some(Cleaned {
                    path_lower: n.path.to_lowercase(),
                    size: n.size,
                    size_on_disk: n.size_on_disk,
                    files: if n.is_dir { n.file_count } else { 1 },
                    category: self
                        .items_by_id
                        .get(&id)
                        .map(|&ii| self.items[ii].category)
                        .unwrap_or(n.category),
                    node_idx,
                })
            } else {
                self.items_by_id.get(&id).map(|&ii| {
                    let it = &self.items[ii];
                    Cleaned {
                        path_lower: it.path.to_lowercase(),
                        size: it.size,
                        size_on_disk: it.size_on_disk,
                        files: if it.is_dir { it.file_count } else { 1 },
                        category: it.category,
                        node_idx: None,
                    }
                })
            };
            if let Some(mut c) = entry {
                let trimmed_len = c.path_lower.trim_end_matches('\\').len();
                if trimmed_len > 0 {
                    c.path_lower.truncate(trimmed_len);
                }
                cleaned.push(c);
            }
        }

        let cleaned_paths: HashSet<String> =
            cleaned.iter().map(|c| c.path_lower.clone()).collect();
        let under_cleaned = |path_lower: &str| -> bool {
            !cleaned_paths.is_empty() && has_ancestor_in(path_lower, &cleaned_paths)
        };
        let is_removed = |id: u64, path: &str| -> bool {
            cleaned_ids.contains(&id) || under_cleaned(&path.to_lowercase())
        };

        // Only top-level cleaned entries are subtracted (a cleaned file inside a cleaned folder
        // is already included in the folder's totals). Same path twice is counted once.
        let mut seen_paths: HashSet<&str> = HashSet::new();
        let top_level: Vec<&Cleaned> = cleaned
            .iter()
            .filter(|c| !under_cleaned(&c.path_lower))
            .filter(|c| seen_paths.insert(c.path_lower.as_str()))
            .collect();

        // ---- Tree: remove subtrees and subtract from every ancestor ----
        let mut nodes = self.nodes.clone();
        let mut removed_nodes: HashSet<usize> = HashSet::new();
        for c in &top_level {
            let Some(idx) = c.node_idx else { continue };
            if removed_nodes.contains(&idx) {
                continue;
            }
            let (size, sod, fc) = (nodes[idx].size, nodes[idx].size_on_disk, nodes[idx].file_count);
            let mut parent = nodes[idx].parent_id;
            if let Some(p) = parent {
                nodes[p].children.retain(|&ch| ch != idx);
            }
            while let Some(p) = parent {
                let pn = &mut nodes[p];
                pn.size = pn.size.saturating_sub(size);
                pn.size_on_disk = pn.size_on_disk.saturating_sub(sod);
                pn.file_count = pn.file_count.saturating_sub(fc);
                parent = pn.parent_id;
            }
            let mut stack = vec![idx];
            while let Some(i) = stack.pop() {
                if removed_nodes.insert(i) {
                    stack.extend(nodes[i].children.iter().copied());
                }
            }
        }
        let mut removed_dirs: u64 = 0;
        for &i in &removed_nodes {
            let n = &mut nodes[i];
            if n.is_dir {
                removed_dirs += 1;
            }
            n.size = 0;
            n.size_on_disk = 0;
            n.file_count = 0;
            n.children.clear();
        }
        let removed_node_ids: HashSet<u64> = removed_nodes.iter().map(|&i| self.nodes[i].id).collect();

        // ---- Items ----
        let mut items: Vec<Item> = Vec::with_capacity(self.items.len());
        let mut large_removed_count: u64 = 0;
        let mut large_removed_bytes: u64 = 0;
        for it in &self.items {
            if removed_node_ids.contains(&it.id) || is_removed(it.id, &it.path) {
                if !it.is_dir && it.size_on_disk >= LARGE_FILE_BYTES {
                    large_removed_count += 1;
                    large_removed_bytes = large_removed_bytes.saturating_add(it.size_on_disk);
                }
                continue;
            }
            let mut kept = it.clone();
            // Folder items that contained cleaned content shrink with their tree node.
            if kept.is_dir {
                if let Some(&ni) = node_index.get(&kept.id) {
                    kept.size = nodes[ni].size;
                    kept.size_on_disk = nodes[ni].size_on_disk;
                    kept.file_count = nodes[ni].file_count;
                }
            }
            items.push(kept);
        }

        let mut items_by_id = HashMap::with_capacity(items.len());
        let mut rule_totals: HashMap<String, (u64, u64)> = HashMap::new();
        for (idx, it) in items.iter().enumerate() {
            items_by_id.insert(it.id, idx);
            if let Some(ref rid) = it.rule_id {
                let re = rule_totals.entry(rid.clone()).or_insert((0, 0));
                re.0 = re.0.saturating_add(it.size_on_disk);
                re.1 = re.1.saturating_add(1);
            }
        }

        let mut rule_groups: Vec<RuleGroup> = self
            .rule_groups
            .iter()
            .filter_map(|g| {
                let &(bytes, cnt) = rule_totals.get(&g.rule_id)?;
                if cnt == 0 {
                    return None;
                }
                let mut cloned = g.clone();
                cloned.total_on_disk = bytes;
                cloned.item_count = cnt;
                Some(cloned)
            })
            .collect();
        rule_groups.sort_by_key(|g| std::cmp::Reverse(g.total_on_disk));

        // ---- Summary: subtract from the scan-time totals ----
        let mut summary = self.summary.clone();
        for c in &top_level {
            summary.total_on_disk = summary.total_on_disk.saturating_sub(c.size_on_disk);
            summary.total_bytes = summary.total_bytes.saturating_sub(c.size);
            summary.total_files = summary.total_files.saturating_sub(c.files);
            if let Some(cb) = summary
                .by_category
                .iter_mut()
                .find(|cb| cb.category == c.category)
            {
                cb.bytes = cb.bytes.saturating_sub(c.size_on_disk);
                cb.count = cb.count.saturating_sub(c.files);
            }
        }
        summary.total_dirs = summary.total_dirs.saturating_sub(removed_dirs);
        summary.by_category.retain(|cb| cb.bytes > 0 || cb.count > 0);
        summary.by_category.sort_by_key(|c| std::cmp::Reverse(c.bytes));
        summary.large_files_count = summary.large_files_count.saturating_sub(large_removed_count);
        summary.large_files_bytes = summary.large_files_bytes.saturating_sub(large_removed_bytes);
        // Same algorithm as scan time (items + "unknown = review" remainder) on the new totals.
        summary.by_safety = tally_by_safety(&items, summary.total_on_disk);
        summary.reclaimable_bytes = summary
            .by_safety
            .safe
            .saturating_add(summary.by_safety.rebuildable);
        summary.top_folders = compute_top_folders(&nodes);

        let root_ids: Vec<usize> = self
            .root_ids
            .iter()
            .copied()
            .filter(|i| !removed_nodes.contains(i))
            .collect();

        let projects_vec = self
            .projects
            .lock()
            .map(|p| {
                p.iter()
                    .filter(|proj| {
                        let root_gone = node_index
                            .get(&proj.id)
                            .is_some_and(|ni| removed_nodes.contains(ni));
                        !root_gone && !is_removed(proj.id, &proj.root)
                    })
                    .map(|proj| {
                        let mut cp = proj.clone();
                        cp.artifacts.retain(|a| !is_removed(a.item_id, &a.path));
                        cp.artifact_item_ids = cp.artifacts.iter().map(|a| a.item_id).collect();
                        cp.rebuildable = cp.artifacts.iter().map(|a| a.size_on_disk).sum();
                        if let Some(&ni) = node_index.get(&cp.id) {
                            cp.total = nodes[ni].size_on_disk;
                        }
                        cp
                    })
                    .collect()
            })
            .unwrap_or_default();

        ScanResult {
            summary,
            nodes,
            root_ids,
            items,
            items_by_id,
            rule_groups,
            projects: Mutex::new(projects_vec),
            git_checked: AtomicBool::new(
                self.git_checked.load(std::sync::atomic::Ordering::Relaxed),
            ),
        }
    }
}

/// Large-file threshold used for the dashboard "large files" counters.
pub const LARGE_FILE_BYTES: u64 = 500 * 1024 * 1024;

/// True when any strict ancestor of `path_lower` (already lowercased) is in `set`.
pub fn has_ancestor_in(path_lower: &str, set: &HashSet<String>) -> bool {
    Path::new(path_lower)
        .ancestors()
        .skip(1)
        .filter_map(|a| a.to_str())
        .any(|a| !a.is_empty() && (set.contains(a) || set.contains(a.trim_end_matches('\\'))))
}

/// Safety breakdown: every item not nested (by rule) inside a folder item is counted in its
/// bucket; any bytes not covered by items are "unknown = review".
pub fn tally_by_safety(items: &[Item], total_on_disk: u64) -> SafetyBreakdown {
    let dir_paths: HashSet<String> = items
        .iter()
        .filter(|i| i.is_dir)
        .map(|i| i.path.to_lowercase().trim_end_matches('\\').to_string())
        .collect();

    let mut by_safety = SafetyBreakdown::default();
    let mut accounted: u64 = 0;
    for item in items {
        let nested_under_dir_item = !item.is_dir
            && item.rule_id.is_some()
            && !dir_paths.is_empty()
            && has_ancestor_in(&item.path.to_lowercase(), &dir_paths);
        if nested_under_dir_item {
            continue;
        }
        let b = item.size_on_disk;
        accounted = accounted.saturating_add(b);
        let bucket = match item.safety {
            Safety::Safe => &mut by_safety.safe,
            Safety::Rebuildable => &mut by_safety.rebuildable,
            Safety::Review => &mut by_safety.review,
            Safety::NotRecommended => &mut by_safety.not_recommended,
            Safety::Locked => &mut by_safety.locked,
        };
        *bucket = bucket.saturating_add(b);
    }
    if total_on_disk > accounted {
        by_safety.review = by_safety.review.saturating_add(total_on_disk - accounted);
    }
    by_safety
}

/// The 8 biggest folders at depth 1..=3.
pub fn compute_top_folders(nodes: &[TreeNode]) -> Vec<BigFolderEntry> {
    let mut top: Vec<BigFolderEntry> = nodes
        .iter()
        .filter(|n| n.is_dir && n.depth >= 1 && n.depth <= 3 && n.size_on_disk > 0)
        .map(|n| BigFolderEntry {
            node_id: n.id,
            name: n.name.clone(),
            path: n.path.clone(),
            size_on_disk: n.size_on_disk,
            file_count: n.file_count,
            safety: n.safety,
        })
        .collect();
    top.sort_by_key(|a| std::cmp::Reverse(a.size_on_disk));
    top.truncate(8);
    top
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use crate::models::{CategoryBreakdown, ScanMode};

    pub fn summary(scan_id: &str, roots: Vec<String>) -> ScanSummary {
        ScanSummary {
            scan_id: scan_id.to_string(),
            roots,
            mode: ScanMode::Full,
            total_files: 0,
            total_dirs: 0,
            total_bytes: 0,
            total_on_disk: 0,
            access_denied_count: 0,
            elapsed_ms: 0,
            finished_at: 0,
            reclaimable_bytes: 0,
            by_safety: SafetyBreakdown::default(),
            by_category: Vec::<CategoryBreakdown>::new(),
            top_folders: Vec::new(),
            large_files_count: 0,
            large_files_bytes: 0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn node(
        id: u64,
        parent: Option<usize>,
        children: Vec<usize>,
        depth: usize,
        path: &str,
        is_dir: bool,
        bytes: u64,
        files: u64,
        safety: Safety,
    ) -> TreeNode {
        TreeNode {
            id,
            parent_id: parent,
            children,
            depth,
            name: Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string()),
            path: path.to_string(),
            is_dir,
            size: bytes,
            size_on_disk: bytes,
            file_count: files,
            modified: 0,
            safety,
            category: Category::Other,
            flags: ItemFlags::default(),
        }
    }

    pub fn item_from(n: &TreeNode, safety: Safety, category: Category, rule: Option<&str>) -> Item {
        Item {
            id: n.id,
            path: n.path.clone(),
            name: n.name.clone(),
            is_dir: n.is_dir,
            size: n.size,
            size_on_disk: n.size_on_disk,
            file_count: n.file_count,
            modified: 0,
            accessed: 0,
            safety,
            category,
            rule_id: rule.map(str::to_string),
            flags: ItemFlags::default(),
        }
    }

    pub fn scan(summary: ScanSummary, nodes: Vec<TreeNode>, items: Vec<Item>) -> ScanResult {
        let items_by_id = items.iter().enumerate().map(|(i, it)| (it.id, i)).collect();
        ScanResult {
            summary,
            root_ids: vec![0],
            nodes,
            items,
            items_by_id,
            rule_groups: Vec::new(),
            projects: Mutex::new(Vec::new()),
            git_checked: AtomicBool::new(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;
    use crate::models::CategoryBreakdown;

    #[test]
    fn test_without_cleaned_items_subtracts_instead_of_collapsing() {
        // C:\t (300) ── cache\ (200, Safe dir item) ── big.bin (150, nested rule item) + 50 untracked
        //          └── keep.txt (100, Review)
        let nodes = vec![
            node(1, None, vec![1, 3], 0, r"C:\t", true, 300, 3, Safety::Review),
            node(2, Some(0), vec![2], 1, r"C:\t\cache", true, 200, 2, Safety::Safe),
            node(3, Some(1), vec![], 2, r"C:\t\cache\big.bin", false, 150, 1, Safety::Safe),
            node(4, Some(0), vec![], 1, r"C:\t\keep.txt", false, 100, 1, Safety::Review),
        ];
        let items = vec![
            item_from(&nodes[1], Safety::Safe, Category::AppCache, Some("r.cache")),
            item_from(&nodes[2], Safety::Safe, Category::AppCache, Some("r.cache")),
            item_from(&nodes[3], Safety::Review, Category::Documents, None),
        ];
        let mut sum = summary("s", vec![r"C:\t".to_string()]);
        sum.total_on_disk = 300;
        sum.total_bytes = 300;
        sum.total_files = 3;
        sum.total_dirs = 2;
        sum.by_category = vec![
            CategoryBreakdown { category: Category::AppCache, bytes: 200, count: 2 },
            CategoryBreakdown { category: Category::Documents, bytes: 100, count: 1 },
        ];
        sum.by_safety = tally_by_safety(&items, 300);
        assert_eq!(sum.by_safety.safe, 200);
        assert_eq!(sum.by_safety.review, 100);
        sum.top_folders = compute_top_folders(&nodes);
        let res = scan(sum, nodes, items);

        // Clean the folder AND the file inside it (nested selection must not double-subtract).
        let cleaned: HashSet<u64> = [2u64, 3u64].into_iter().collect();
        let pruned = res.without_cleaned_items(&cleaned);

        assert_eq!(pruned.summary.total_on_disk, 100);
        assert_eq!(pruned.summary.total_bytes, 100);
        assert_eq!(pruned.summary.total_files, 1);
        assert_eq!(pruned.summary.total_dirs, 1);
        assert_eq!(pruned.summary.by_safety.safe, 0);
        assert_eq!(pruned.summary.by_safety.review, 100);
        assert_eq!(pruned.summary.reclaimable_bytes, 0);
        assert_eq!(pruned.summary.by_category.len(), 1);
        assert_eq!(pruned.summary.by_category[0].category, Category::Documents);
        assert!(pruned.summary.top_folders.is_empty());

        // Tree: root shrank, cleaned subtree detached.
        assert_eq!(pruned.nodes[0].size_on_disk, 100);
        assert_eq!(pruned.nodes[0].file_count, 1);
        assert_eq!(pruned.nodes[0].children, vec![3]);
        let kids = pruned.get_tree_children(None);
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].size_on_disk, 100);

        // Items.
        assert_eq!(pruned.items.len(), 1);
        assert_eq!(pruned.items[0].id, 4);
        assert!(pruned.items_by_id.contains_key(&4));

        // A second clean on the pruned scan keeps subtracting from the right base.
        let again = pruned.without_cleaned_items(&[4u64].into_iter().collect());
        assert_eq!(again.summary.total_on_disk, 0);
        assert_eq!(again.summary.by_safety.review, 0);
    }

    #[test]
    fn test_has_ancestor_in() {
        let set: HashSet<String> = [r"c:\a\b".to_string()].into_iter().collect();
        assert!(has_ancestor_in(r"c:\a\b\c.txt", &set));
        assert!(!has_ancestor_in(r"c:\a\b", &set));
        assert!(!has_ancestor_in(r"c:\a\bc\d", &set));
    }
}
