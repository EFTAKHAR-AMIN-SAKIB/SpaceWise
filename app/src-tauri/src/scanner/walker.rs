use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use jwalk::WalkDir;

use crate::error::AppError;
use crate::models::{
    BigFolderEntry, Category, CategoryBreakdown, Item, ItemFlags, Safety, SafetyBreakdown,
    ScanMode, ScanProgress, ScanSummary,
};
use crate::platform::windows::{
    detect_cloud_roots, inspect_file, is_dir_reparse_point, is_path_cloud_synced,
};
use crate::scanner::categories::classify_category;
use crate::scanner::tree::{ScanResult, TreeNode};

const ONE_MB: u64 = 1024 * 1024;
const LARGE_FILE_THRESHOLD: u64 = 500 * 1024 * 1024;
const MAX_STORED_ITEMS: usize = 200_000;

fn system_time_to_ms(t: std::io::Result<SystemTime>) -> i64 {
    t.ok()
        .and_then(|st| st.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn quick_scan_roots(selected_roots: &[String]) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(temp) = std::env::var("TEMP") {
        candidates.push(PathBuf::from(temp));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let local_path = PathBuf::from(local);
        candidates.push(local_path.join("Temp"));
        candidates.push(local_path.join("CrashDumps"));
        candidates.push(local_path.join("npm-cache"));
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let home = PathBuf::from(profile);
        candidates.push(home.join("Downloads"));
        candidates.push(home.join("Pictures").join("Screenshots"));
    }

    let mut deduped = Vec::new();
    for p in candidates {
        if !p.exists() {
            continue;
        }
        if !selected_roots.is_empty() {
            let p_str = p.to_string_lossy().to_lowercase();
            let matches_root = selected_roots
                .iter()
                .any(|r| p_str.starts_with(&r.to_lowercase()));
            if !matches_root {
                continue;
            }
        }
        let norm = p.to_string_lossy().to_lowercase();
        if !deduped.iter().any(|existing: &PathBuf| {
            existing.to_string_lossy().to_lowercase() == norm
        }) {
            deduped.push(p);
        }
    }
    deduped
}

fn normalize_root_input(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        PathBuf::from(format!(r"{trimmed}\"))
    } else {
        PathBuf::from(trimmed)
    }
}

pub fn run_scan_sync<F>(
    scan_id: String,
    mode: ScanMode,
    roots: Vec<String>,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<Option<ScanResult>, AppError>
where
    F: Fn(ScanProgress) + Send + Sync,
{
    let scan_roots: Vec<PathBuf> = match mode {
        ScanMode::Quick => {
            let qr = quick_scan_roots(&roots);
            if qr.is_empty() {
                roots.iter().map(|r| normalize_root_input(r)).collect()
            } else {
                qr
            }
        }
        ScanMode::Full => roots.iter().map(|r| normalize_root_input(r)).collect(),
    };

    if scan_roots.is_empty() {
        return Err(AppError::InvalidInput(
            "No scan roots provided".to_string(),
        ));
    }

    let started = Instant::now();
    let mut last_emit = Instant::now();
    let cloud_roots = detect_cloud_roots();

    let mut nodes: Vec<TreeNode> = Vec::with_capacity(8_192);
    let mut root_ids: Vec<usize> = Vec::with_capacity(scan_roots.len());
    let mut dir_index: HashMap<PathBuf, usize> = HashMap::with_capacity(8_192);
    let mut items: Vec<Item> = Vec::with_capacity(4_096);
    let mut items_by_id: HashMap<u64, usize> = HashMap::new();
    let mut seen_hardlinks: HashSet<(u32, u64)> = HashSet::new();
    let mut category_totals: HashMap<Category, (u64, u64)> = HashMap::new();

    let mut next_id: u64 = 1;
    let mut total_files: u64 = 0;
    let mut total_dirs: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_on_disk: u64 = 0;
    let mut access_denied_count: u64 = 0;
    let mut large_files_count: u64 = 0;
    let mut large_files_bytes: u64 = 0;

    for root in &scan_roots {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        if !root.exists() {
            continue;
        }

        let root_idx = nodes.len();
        let root_id = next_id;
        next_id += 1;
        let root_str = root.to_string_lossy().to_string();
        let root_name = root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| root_str.clone());

        nodes.push(TreeNode {
            id: root_id,
            parent_id: None,
            children: Vec::new(),
            depth: 0,
            name: root_name,
            path: root_str.clone(),
            is_dir: true,
            size: 0,
            size_on_disk: 0,
            file_count: 0,
            modified: 0,
            safety: Safety::Review,
            category: Category::Other,
            flags: ItemFlags::default(),
        });
        root_ids.push(root_idx);
        dir_index.insert(root.clone(), root_idx);
        total_dirs += 1;

        let walker = WalkDir::new(root)
            .skip_hidden(false)
            .follow_links(false)
            .process_read_dir(|_depth, _path, _read_dir_state, children| {
                for entry in children.iter_mut().flatten() {
                    if entry.file_type.is_dir() && is_dir_reparse_point(&entry.path()) {
                        entry.read_children_path = None;
                    }
                }
            });

        for entry_res in walker {
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }

            let entry = match entry_res {
                Ok(e) => e,
                Err(_) => {
                    access_denied_count += 1;
                    continue;
                }
            };

            let path = entry.path();
            if entry.depth == 0 {
                continue;
            }

            let path_str = path.to_string_lossy().to_string();
            let path_lower = path_str.to_lowercase();
            let name = entry.file_name.to_string_lossy().to_string();
            let name_lower = name.to_lowercase();
            let is_dir = entry.file_type.is_dir();

            if is_dir {
                let is_reparse = is_dir_reparse_point(&path);
                let parent_idx = path
                    .parent()
                    .and_then(|p| dir_index.get(p).copied())
                    .unwrap_or(root_idx);
                let node_idx = nodes.len();
                let node_id = next_id;
                next_id += 1;

                let cat = classify_category(&path_lower, &name_lower, true);
                let cloud_synced = is_path_cloud_synced(&path_lower, &cloud_roots);

                nodes.push(TreeNode {
                    id: node_id,
                    parent_id: Some(parent_idx),
                    children: Vec::new(),
                    depth: entry.depth,
                    name,
                    path: path_str.clone(),
                    is_dir: true,
                    size: 0,
                    size_on_disk: 0,
                    file_count: 0,
                    modified: entry
                        .metadata()
                        .map(|m| system_time_to_ms(m.modified()))
                        .unwrap_or(0),
                    safety: Safety::Review,
                    category: cat,
                    flags: ItemFlags {
                        cloud_synced,
                        reparse_point: is_reparse,
                        ..Default::default()
                    },
                });
                nodes[parent_idx].children.push(node_idx);
                dir_index.insert(path, node_idx);
                total_dirs += 1;
            } else {
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => {
                        access_denied_count += 1;
                        continue;
                    }
                };
                let logical_size = meta.len();
                let check_hl = logical_size >= 65_536
                    || path_lower.contains("pnpm")
                    || path_lower.contains("winsxs");
                let win_meta = inspect_file(&path, logical_size, check_hl);

                let mut effective_on_disk = win_meta.size_on_disk;
                if let Some(hl_key) = win_meta.hardlink_key {
                    if !seen_hardlinks.insert(hl_key) {
                        effective_on_disk = 0;
                    }
                }

                let modified = system_time_to_ms(meta.modified());
                let accessed = system_time_to_ms(meta.accessed());
                let cat = classify_category(&path_lower, &name_lower, false);
                let cloud_synced = is_path_cloud_synced(&path_lower, &cloud_roots);

                total_files += 1;
                total_bytes += logical_size;
                total_on_disk += effective_on_disk;

                let cat_entry = category_totals.entry(cat).or_insert((0, 0));
                cat_entry.0 += effective_on_disk;
                cat_entry.1 += 1;

                if effective_on_disk >= LARGE_FILE_THRESHOLD {
                    large_files_count += 1;
                    large_files_bytes += effective_on_disk;
                }

                let parent_idx = path
                    .parent()
                    .and_then(|p| dir_index.get(p).copied())
                    .unwrap_or(root_idx);
                nodes[parent_idx].size += logical_size;
                nodes[parent_idx].size_on_disk += effective_on_disk;
                nodes[parent_idx].file_count += 1;

                let should_keep_item = items.len() < MAX_STORED_ITEMS
                    && (effective_on_disk >= ONE_MB
                        || matches!(
                            cat,
                            Category::Screenshots
                                | Category::Installers
                                | Category::Archives
                                | Category::DiskImages
                                | Category::VirtualDisks
                                | Category::Downloads
                        ));

                if should_keep_item {
                    let item_id = next_id;
                    next_id += 1;
                    let flags = ItemFlags {
                        cloud_synced,
                        cloud_placeholder: win_meta.is_cloud_placeholder,
                        reparse_point: win_meta.is_reparse_point,
                        ..Default::default()
                    };

                    let file_node_idx = nodes.len();
                    nodes.push(TreeNode {
                        id: item_id,
                        parent_id: Some(parent_idx),
                        children: Vec::new(),
                        depth: entry.depth,
                        name: name.clone(),
                        path: path_str.clone(),
                        is_dir: false,
                        size: logical_size,
                        size_on_disk: effective_on_disk,
                        file_count: 1,
                        modified,
                        safety: Safety::Review,
                        category: cat,
                        flags: flags.clone(),
                    });
                    nodes[parent_idx].children.push(file_node_idx);

                    let item_idx = items.len();
                    items.push(Item {
                        id: item_id,
                        path: path_str.clone(),
                        name,
                        is_dir: false,
                        size: logical_size,
                        size_on_disk: effective_on_disk,
                        file_count: 1,
                        modified,
                        accessed,
                        safety: Safety::Review,
                        category: cat,
                        rule_id: None,
                        flags,
                    });
                    items_by_id.insert(item_id, item_idx);
                }
            }

            if last_emit.elapsed().as_millis() >= 150 {
                last_emit = Instant::now();
                on_progress(ScanProgress {
                    scan_id: scan_id.clone(),
                    files: total_files,
                    dirs: total_dirs,
                    bytes: total_on_disk,
                    current_path: path_str,
                    errors: access_denied_count,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                    phase: "scanning".to_string(),
                });
            }
        }
    }

    // Bottom-up roll-up of directory totals by descending depth.
    let mut dir_indices: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| if n.is_dir { Some(i) } else { None })
        .collect();
    dir_indices.sort_by(|&a, &b| nodes[b].depth.cmp(&nodes[a].depth));

    for idx in dir_indices {
        if let Some(parent_idx) = nodes[idx].parent_id {
            let s = nodes[idx].size;
            let sod = nodes[idx].size_on_disk;
            let fc = nodes[idx].file_count;
            nodes[parent_idx].size += s;
            nodes[parent_idx].size_on_disk += sod;
            nodes[parent_idx].file_count += fc;
        }
    }

    let mut top_candidates: Vec<BigFolderEntry> = nodes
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
    top_candidates.sort_by_key(|a| std::cmp::Reverse(a.size_on_disk));
    top_candidates.truncate(8);

    let mut by_category: Vec<CategoryBreakdown> = category_totals
        .into_iter()
        .map(|(category, (bytes, count))| CategoryBreakdown {
            category,
            bytes,
            count,
        })
        .collect();
    by_category.sort_by_key(|a| std::cmp::Reverse(a.bytes));

    let finished_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    // Phase 2: Unknown = Review (rule engine comes in Phase 3, so Safe/Rebuildable = 0 here).
    let by_safety = SafetyBreakdown {
        review: total_on_disk,
        ..Default::default()
    };

    let summary = ScanSummary {
        scan_id,
        roots: scan_roots
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        mode,
        total_files,
        total_dirs,
        total_bytes,
        total_on_disk,
        access_denied_count,
        elapsed_ms: started.elapsed().as_millis() as u64,
        finished_at,
        reclaimable_bytes: 0,
        by_safety,
        by_category,
        top_folders: top_candidates,
        large_files_count,
        large_files_bytes,
    };

    Ok(Some(ScanResult {
        summary,
        nodes,
        root_ids,
        items,
        items_by_id,
    }))
}
