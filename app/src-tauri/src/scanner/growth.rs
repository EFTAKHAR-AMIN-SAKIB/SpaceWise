//! "What grew?" — compares a scan with an earlier scan of the same drives (all on this PC).

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::models::{GrowthEntry, ScanGrowth, ScanMode};
use crate::scanner::tree::ScanResult;

/// Folders smaller than this are not remembered.
const MIN_TRACKED_BYTES: u64 = 5 * 1024 * 1024;
/// Growth smaller than this is not worth showing.
const MIN_GROWTH_BYTES: u64 = 100 * 1024 * 1024;
const MAX_DEPTH: usize = 4;
const MAX_ENTRIES: usize = 6;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub total: u64,
    /// Lowercase folder path → size on disk.
    pub folders: HashMap<String, u64>,
}

/// Only scans of the same places, in the same mode, with the same exclusions are comparable.
pub fn snapshot_key(mode: ScanMode, roots: &[String], excluded: &[String]) -> String {
    let norm = |list: &[String]| {
        let mut v: Vec<String> = list
            .iter()
            .map(|r| r.trim_end_matches('\\').to_lowercase())
            .collect();
        v.sort();
        v.join("|")
    };
    format!("{mode:?}#{}#{}", norm(roots), norm(excluded))
}

pub fn take_snapshot(scan: &ScanResult) -> Snapshot {
    Snapshot {
        total: scan.summary.total_on_disk,
        folders: scan
            .nodes
            .iter()
            .filter(|n| {
                n.is_dir && (1..=MAX_DEPTH).contains(&n.depth) && n.size_on_disk >= MIN_TRACKED_BYTES
            })
            .map(|n| (n.path.to_lowercase(), n.size_on_disk))
            .collect(),
    }
}

/// The folders that grew most since `before`. A folder is left out when one folder inside it
/// explains most of its growth, so the list points at the real cause.
pub fn compare(before: &Snapshot, since_ts: i64, scan: &ScanResult) -> ScanGrowth {
    let mut grown: Vec<GrowthEntry> = scan
        .nodes
        .iter()
        .filter(|n| n.is_dir && (1..=MAX_DEPTH).contains(&n.depth))
        .filter_map(|n| {
            let old = before.folders.get(&n.path.to_lowercase()).copied().unwrap_or(0);
            let grew = n.size_on_disk.saturating_sub(old);
            (grew >= MIN_GROWTH_BYTES).then(|| GrowthEntry {
                name: n.name.clone(),
                path: n.path.clone(),
                grew_bytes: grew,
                size_on_disk: n.size_on_disk,
            })
        })
        .collect();

    let explained: Vec<bool> = grown
        .iter()
        .map(|g| {
            grown.iter().any(|c| {
                c.path.len() > g.path.len()
                    && Path::new(&c.path).starts_with(&g.path)
                    && c.grew_bytes >= g.grew_bytes / 10 * 7
            })
        })
        .collect();
    let mut keep = explained.iter().map(|e| !e);
    grown.retain(|_| keep.next().unwrap_or(false));
    grown.sort_by_key(|g| std::cmp::Reverse(g.grew_bytes));
    grown.truncate(MAX_ENTRIES);

    ScanGrowth {
        since_ts,
        total_before: before.total,
        total_now: scan.summary.total_on_disk,
        folders: grown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Safety;
    use crate::scanner::tree::test_support::{node, scan, summary};

    const MB: u64 = 1024 * 1024;

    fn result(videos: u64, docs: u64) -> ScanResult {
        let total = videos + docs;
        let r = Safety::Review;
        let nodes = vec![
            node(1, None, vec![1], 0, r"D:\", true, total, 2, r),
            node(2, Some(0), vec![2, 3], 1, r"D:\Me", true, total, 2, r),
            node(3, Some(1), vec![], 2, r"D:\Me\Videos", true, videos, 1, r),
            node(4, Some(1), vec![], 2, r"D:\Me\Docs", true, docs, 1, r),
        ];
        let mut s = summary("g", vec![r"D:\".to_string()]);
        s.total_on_disk = total;
        scan(s, nodes, vec![])
    }

    #[test]
    fn test_points_at_the_folder_that_really_grew() {
        let before = take_snapshot(&result(500 * MB, 200 * MB));
        let g = compare(&before, 1_000, &result(2000 * MB, 210 * MB));
        assert_eq!(g.since_ts, 1_000);
        assert_eq!((g.total_before, g.total_now), (700 * MB, 2210 * MB));
        // "Me" grew only because of Videos; Docs grew too little to mention.
        assert_eq!(g.folders.len(), 1);
        assert_eq!(g.folders[0].path, r"D:\Me\Videos");
        assert_eq!(g.folders[0].grew_bytes, 1500 * MB);

        assert!(compare(&before, 1, &result(100 * MB, 200 * MB)).folders.is_empty());
    }

    #[test]
    fn test_key_ignores_order_but_not_mode_or_exclusions() {
        let k = |m, r: &[&str], e: &[&str]| {
            let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
            snapshot_key(m, &v(r), &v(e))
        };
        let a = k(ScanMode::Full, &["C:\\", "D:\\"], &[]);
        assert_eq!(a, k(ScanMode::Full, &["d:", "c:"], &[]));
        assert_ne!(a, k(ScanMode::Quick, &["C:\\", "D:\\"], &[]));
        assert_ne!(a, k(ScanMode::Full, &["C:\\", "D:\\"], &["D:\\x"]));
    }
}
