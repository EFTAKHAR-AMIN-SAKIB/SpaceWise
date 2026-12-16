use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use crate::models::{
    Category, Item, ItemFlags, ItemsFilter, ItemsPage, Project, RuleGroup, Safety, ScanSummary,
    TreeNodeDto,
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
}
