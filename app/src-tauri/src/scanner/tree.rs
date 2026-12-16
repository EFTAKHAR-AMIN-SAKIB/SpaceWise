use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use crate::models::{
    Category, CategoryBreakdown, Item, ItemFlags, ItemsFilter, ItemsPage, Project, RuleGroup,
    Safety, SafetyBreakdown, ScanSummary, TreeNodeDto,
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

    /// Returns a cloned `ScanResult` with cleaned items/subtrees removed and totals recalculated.
    pub fn without_cleaned_items(&self, cleaned_ids: &HashSet<u64>) -> ScanResult {
        let mut cleaned_prefixes: Vec<String> = Vec::new();
        for &id in cleaned_ids {
            if let Some(p) = self.resolve_item_path(id) {
                let low = p.to_string_lossy().to_lowercase();
                if !low.is_empty() {
                    cleaned_prefixes.push(format!("{low}\\"));
                }
            }
        }

        let is_removed = |id: u64, path: &str| -> bool {
            if cleaned_ids.contains(&id) {
                return true;
            }
            if cleaned_prefixes.is_empty() {
                return false;
            }
            let low = path.to_lowercase();
            cleaned_prefixes.iter().any(|pref| low.starts_with(pref))
        };

        let items: Vec<Item> = self
            .items
            .iter()
            .filter(|it| !is_removed(it.id, &it.path))
            .cloned()
            .collect();

        let mut items_by_id = HashMap::with_capacity(items.len());
        let mut by_safety = SafetyBreakdown {
            safe: 0,
            rebuildable: 0,
            review: 0,
            not_recommended: 0,
            locked: 0,
        };
        let mut cat_map: HashMap<Category, (u64, u64)> = HashMap::new();
        let mut rule_totals: HashMap<String, (u64, u64)> = HashMap::new();
        let mut large_files_count: u64 = 0;
        let mut large_files_bytes: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_on_disk: u64 = 0;

        for (idx, it) in items.iter().enumerate() {
            items_by_id.insert(it.id, idx);
            total_bytes = total_bytes.saturating_add(it.size);
            total_on_disk = total_on_disk.saturating_add(it.size_on_disk);
            match it.safety {
                Safety::Safe => by_safety.safe = by_safety.safe.saturating_add(it.size_on_disk),
                Safety::Rebuildable => {
                    by_safety.rebuildable = by_safety.rebuildable.saturating_add(it.size_on_disk);
                }
                Safety::Review => by_safety.review = by_safety.review.saturating_add(it.size_on_disk),
                Safety::NotRecommended => {
                    by_safety.not_recommended =
                        by_safety.not_recommended.saturating_add(it.size_on_disk);
                }
                Safety::Locked => by_safety.locked = by_safety.locked.saturating_add(it.size_on_disk),
            }
            let entry = cat_map.entry(it.category).or_insert((0, 0));
            entry.0 = entry.0.saturating_add(it.size_on_disk);
            entry.1 = entry.1.saturating_add(1);
            if let Some(ref rid) = it.rule_id {
                let re = rule_totals.entry(rid.clone()).or_insert((0, 0));
                re.0 = re.0.saturating_add(it.size_on_disk);
                re.1 = re.1.saturating_add(1);
            }
            if !it.is_dir && it.size_on_disk >= 500 * 1024 * 1024 {
                large_files_count += 1;
                large_files_bytes = large_files_bytes.saturating_add(it.size_on_disk);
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

        let mut by_category: Vec<CategoryBreakdown> = cat_map
            .into_iter()
            .map(|(category, (bytes, count))| CategoryBreakdown {
                category,
                bytes,
                count,
            })
            .collect();
        by_category.sort_by_key(|c| std::cmp::Reverse(c.bytes));

        let mut removed_node_indices: HashSet<usize> = HashSet::new();
        for (idx, n) in self.nodes.iter().enumerate() {
            if is_removed(n.id, &n.path) {
                removed_node_indices.insert(idx);
            }
        }
        let mut nodes = self.nodes.clone();
        for (idx, n) in nodes.iter_mut().enumerate() {
            if removed_node_indices.contains(&idx) {
                n.size = 0;
                n.size_on_disk = 0;
                n.children.clear();
            } else {
                n.children.retain(|c| !removed_node_indices.contains(c));
            }
        }

        let mut summary = self.summary.clone();
        summary.total_bytes = total_bytes;
        summary.total_on_disk = total_on_disk;
        summary.total_files = items.iter().filter(|i| !i.is_dir).count() as u64;
        summary.reclaimable_bytes = by_safety.safe.saturating_add(by_safety.rebuildable);
        summary.by_safety = by_safety;
        summary.by_category = by_category;
        summary.large_files_count = large_files_count;
        summary.large_files_bytes = large_files_bytes;
        summary
            .top_folders
            .retain(|tf| !is_removed(tf.node_id, &tf.path));

        let projects_vec = self
            .projects
            .lock()
            .map(|p| {
                p.iter()
                    .map(|proj| {
                        let mut cp = proj.clone();
                        cp.artifacts.retain(|a| !is_removed(a.item_id, &a.path));
                        cp.rebuildable = cp.artifacts.iter().map(|a| a.size_on_disk).sum();
                        cp
                    })
                    .collect()
            })
            .unwrap_or_default();

        ScanResult {
            summary,
            nodes,
            root_ids: self.root_ids.clone(),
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
