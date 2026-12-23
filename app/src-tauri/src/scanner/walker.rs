use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use jwalk::WalkDir;

use crate::error::AppError;
use crate::models::{
    Category, CategoryBreakdown, Item, ItemFlags, RuleGroup, Safety, ScanMode, ScanProgress,
    ScanSummary,
};
use crate::platform::windows::{
    detect_cloud_roots, inspect_file, is_dir_reparse_point, is_path_cloud_synced,
};
use crate::projects::detect::detect_projects;
use crate::rules::classify::Classifier;
use crate::rules::loader::load_default_rules;
use crate::rules::model::RuleTarget;
use crate::rules::paths::{normalize_path, PathResolver};
use crate::sandbox::{default_sandbox_root, is_inside_sandbox};
use crate::scanner::contained::{holds_excluded_folder, mark_with_ancestors, raise_containers};
use crate::scanner::categories::classify_category;
use crate::scanner::tree::{compute_top_folders, tally_by_safety, ScanResult, TreeNode};

const ONE_MB: u64 = 1024 * 1024;
const LARGE_FILE_THRESHOLD: u64 = 500 * 1024 * 1024;
const MAX_STORED_ITEMS: usize = 200_000;

fn system_time_to_ms(t: std::io::Result<SystemTime>) -> i64 {
    t.ok()
        .and_then(|st| st.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn normalize_root_input(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        PathBuf::from(format!(r"{trimmed}\"))
    } else {
        PathBuf::from(trimmed)
    }
}

fn detect_sandbox_base(roots: &[PathBuf]) -> Option<PathBuf> {
    let sb = default_sandbox_root();
    if roots.is_empty() {
        return None;
    }
    if roots.iter().all(|r| is_inside_sandbox(r, &sb)) {
        // If scanning a nested sandbox test dir (e.g. .../spacewise-sandbox/golden-test) that has its own FakeProfile
        if roots.len() == 1 && roots[0].join("FakeProfile").exists() {
            return Some(roots[0].clone());
        }
        return Some(sb);
    }
    None
}

struct DirRuleTrack {
    node_idx: usize,
    rule_id: String,
    safety: Safety,
    category: Category,
    target: RuleTarget,
    is_locked: bool,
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
    run_scan_sync_with_exclusions(scan_id, mode, roots, &[], cancel, on_progress)
}

fn is_path_excluded(norm_path: &str, excluded_norm: &[String]) -> bool {
    excluded_norm
        .iter()
        .any(|ex| norm_path == ex || norm_path.starts_with(&format!(r"{ex}\")))
}

pub fn run_scan_sync_with_exclusions<F>(
    scan_id: String,
    mode: ScanMode,
    roots: Vec<String>,
    excluded_folders: &[String],
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<Option<ScanResult>, AppError>
where
    F: Fn(ScanProgress) + Send + Sync,
{
    let excluded_norm: Vec<String> = excluded_folders
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| normalize_path(std::path::Path::new(s)))
        .collect();
    let raw_roots: Vec<PathBuf> = roots.iter().map(|r| normalize_root_input(r)).collect();
    let sandbox_base = detect_sandbox_base(&raw_roots);
    let resolver = match &sandbox_base {
        Some(base) => PathResolver::for_sandbox(base),
        None => PathResolver::for_system(),
    };

    let loaded_rules = load_default_rules()?;
    let classifier = Classifier::new(resolver, loaded_rules);

    // Quick scan only walks known junk/cache locations. A selected drive with no such locations
    // contributes nothing (it must never silently turn into a full scan of that drive).
    let scan_roots: Vec<PathBuf> = match mode {
        ScanMode::Quick => classifier.quick_scan_roots(&roots),
        ScanMode::Full => raw_roots.clone(),
    };

    if mode == ScanMode::Full && scan_roots.is_empty() {
        return Err(AppError::InvalidInput("No scan roots provided".to_string()));
    }
    let summary_roots: Vec<String> = if scan_roots.is_empty() {
        raw_roots
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect()
    } else {
        scan_roots
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect()
    };

    let started = Instant::now();
    let mut last_emit = Instant::now();
    let cloud_roots = detect_cloud_roots();

    let mut nodes: Vec<TreeNode> = Vec::with_capacity(8_192);
    let mut root_ids: Vec<usize> = Vec::with_capacity(scan_roots.len());
    let mut dir_index: HashMap<PathBuf, usize> = HashMap::with_capacity(8_192);
    let mut dir_rule_info: HashMap<usize, DirRuleTrack> = HashMap::new();
    let mut dir_ancestor_not_rec: HashMap<usize, bool> = HashMap::new();
    let mut dir_self_claimed: HashMap<usize, usize> = HashMap::new();

    let mut items: Vec<Item> = Vec::with_capacity(4_096);
    let mut items_by_id: HashMap<u64, usize> = HashMap::new();
    let mut seen_hardlinks: HashSet<(u32, u64)> = HashSet::new();
    let mut category_totals: HashMap<Category, (u64, u64)> = HashMap::new();

    // Folders that hold something Not recommended (or a folder the user excluded).
    let mut sensitive_inside: HashSet<usize> = HashSet::new();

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

        let root_clf = classifier.classify_path(root, true, 0, false, false);
        let root_locked = root_clf.safety == Safety::Locked;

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
            safety: root_clf.safety,
            category: root_clf.category.unwrap_or(Category::Other),
            flags: ItemFlags {
                locked: root_locked,
                ..Default::default()
            },
        });
        root_ids.push(root_idx);
        dir_index.insert(root.clone(), root_idx);
        dir_ancestor_not_rec.insert(root_idx, root_clf.safety == Safety::NotRecommended);
        if let Some(rid) = root_clf.rule_id {
            dir_rule_info.insert(
                root_idx,
                DirRuleTrack {
                    node_idx: root_idx,
                    rule_id: rid,
                    safety: root_clf.safety,
                    category: root_clf.category.unwrap_or(Category::Other),
                    target: root_clf.target,
                    is_locked: root_locked,
                },
            );
            if root_clf.target == RuleTarget::SelfTarget
                && matches!(root_clf.safety, Safety::Safe | Safety::Rebuildable)
            {
                dir_self_claimed.insert(root_idx, root_idx);
            }
        }
        total_dirs += 1;

        let walker = WalkDir::new(root)
            .skip_hidden(false)
            .follow_links(false)
            .process_read_dir({
                let excluded_norm = excluded_norm.clone();
                move |_depth, _path, _read_dir_state, children| {
                    children.retain(|entry_res| match entry_res {
                        Ok(entry) if entry.file_type.is_dir() => {
                            let np = normalize_path(&entry.path());
                            !is_path_excluded(&np, &excluded_norm)
                        }
                        _ => true,
                    });
                    for entry in children.iter_mut().flatten() {
                        if entry.file_type.is_dir() && is_dir_reparse_point(&entry.path()) {
                            entry.read_children_path = None;
                        }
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
            if is_path_excluded(&normalize_path(&path), &excluded_norm) {
                continue;
            }

            let path_str = path.to_string_lossy().to_string();
            let path_lower = path_str.to_lowercase();
            let name = entry.file_name.to_string_lossy().to_string();
            let name_lower = name.to_lowercase();
            let is_dir = entry.file_type.is_dir();

            let parent_idx = path
                .parent()
                .and_then(|p| dir_index.get(p).copied())
                .unwrap_or(root_idx);
            let parent_not_rec = dir_ancestor_not_rec.get(&parent_idx).copied().unwrap_or(false);
            let parent_claimed_by = dir_self_claimed.get(&parent_idx).copied();

            if is_dir {
                let is_reparse = is_dir_reparse_point(&path);
                let modified = entry
                    .metadata()
                    .map(|m| system_time_to_ms(m.modified()))
                    .unwrap_or(0);
                let clf = classifier.classify_path(
                    &path,
                    true,
                    modified,
                    is_reparse,
                    parent_not_rec,
                );
                let is_locked = clf.safety == Safety::Locked;
                let cloud_synced = is_path_cloud_synced(&path_lower, &cloud_roots);
                let cat = clf
                    .category
                    .unwrap_or_else(|| classify_category(&path_lower, &name_lower, true));

                let node_idx = nodes.len();
                let node_id = next_id;
                next_id += 1;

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
                    modified,
                    safety: clf.safety,
                    category: cat,
                    flags: ItemFlags {
                        cloud_synced,
                        locked: is_locked,
                        reparse_point: is_reparse,
                        ..Default::default()
                    },
                });
                nodes[parent_idx].children.push(node_idx);
                if clf.safety == Safety::NotRecommended && parent_claimed_by.is_none() {
                    mark_with_ancestors(&nodes, &mut sensitive_inside, parent_idx);
                }
                if !excluded_norm.is_empty()
                    && holds_excluded_folder(&normalize_path(&path), &excluded_norm)
                {
                    mark_with_ancestors(&nodes, &mut sensitive_inside, node_idx);
                }
                dir_index.insert(path, node_idx);
                dir_ancestor_not_rec.insert(
                    node_idx,
                    (parent_not_rec && !clf.overrides_ancestor)
                        || clf.safety == Safety::NotRecommended,
                );

                // Inherit self-claim unless overridden by a safe/rebuildable/not_recommended child rule
                if let Some(rid) = clf.rule_id {
                    let claimed = if clf.target == RuleTarget::SelfTarget
                        && matches!(clf.safety, Safety::Safe | Safety::Rebuildable)
                    {
                        Some(node_idx)
                    } else if clf.overrides_ancestor {
                        None
                    } else {
                        parent_claimed_by
                    };
                    if let Some(c_idx) = claimed {
                        dir_self_claimed.insert(node_idx, c_idx);
                    }
                    dir_rule_info.insert(
                        node_idx,
                        DirRuleTrack {
                            node_idx,
                            rule_id: rid,
                            safety: clf.safety,
                            category: cat,
                            target: clf.target,
                            is_locked,
                        },
                    );
                } else if let Some(c_idx) = parent_claimed_by {
                    dir_self_claimed.insert(node_idx, c_idx);
                }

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
                let cloud_synced = is_path_cloud_synced(&path_lower, &cloud_roots);

                let clf = classifier.classify_path(
                    &path,
                    false,
                    modified,
                    win_meta.is_reparse_point,
                    parent_not_rec,
                );
                let cat = clf
                    .category
                    .unwrap_or_else(|| classify_category(&path_lower, &name_lower, false));

                if clf.safety == Safety::NotRecommended && parent_claimed_by.is_none() {
                    mark_with_ancestors(&nodes, &mut sensitive_inside, parent_idx);
                }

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

                nodes[parent_idx].size += logical_size;
                nodes[parent_idx].size_on_disk += effective_on_disk;
                nodes[parent_idx].file_count += 1;

                // If inside a claimed self-target folder (like node_modules or Cache), don't bloat items list
                let inside_claimed_self = parent_claimed_by.is_some() && !clf.overrides_ancestor;
                let has_rule = clf.rule_id.is_some();
                let should_keep_item = !inside_claimed_self
                    && items.len() < MAX_STORED_ITEMS
                    && (has_rule
                        || effective_on_disk >= ONE_MB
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
                        locked: clf.safety == Safety::Locked,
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
                        safety: clf.safety,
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
                        safety: clf.safety,
                        category: cat,
                        rule_id: clf.rule_id,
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

    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    on_progress(ScanProgress {
        scan_id: scan_id.clone(),
        files: total_files,
        dirs: total_dirs,
        bytes: total_on_disk,
        current_path: String::new(),
        errors: access_denied_count,
        elapsed_ms: started.elapsed().as_millis() as u64,
        phase: "finalizing".to_string(),
    });

    // Bottom-up roll-up of directory totals by descending depth.
    let mut dir_indices: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| if n.is_dir { Some(i) } else { None })
        .collect();
    dir_indices.sort_by_key(|&i| std::cmp::Reverse(nodes[i].depth));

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
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }

    // Emit directory-level Items for `target: "self"` matched directories (after roll-up).
    for track in dir_rule_info.values() {
        if track.target != RuleTarget::SelfTarget || track.is_locked {
            continue;
        }
        // Avoid duplicating nested self-claimed directories
        if let Some(&claimer) = dir_self_claimed.get(&track.node_idx) {
            if claimer != track.node_idx {
                continue;
            }
        }
        let n = &nodes[track.node_idx];
        let item_idx = items.len();
        items.push(Item {
            id: n.id,
            path: n.path.clone(),
            name: n.name.clone(),
            is_dir: true,
            size: n.size,
            size_on_disk: n.size_on_disk,
            file_count: n.file_count,
            modified: n.modified,
            accessed: n.modified,
            safety: track.safety,
            category: track.category,
            rule_id: Some(track.rule_id.clone()),
            flags: n.flags.clone(),
        });
        items_by_id.insert(n.id, item_idx);
    }

    let detected_projects = detect_projects(&nodes, &items);
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    // A folder is never safer than what it contains.
    raise_containers(
        &mut nodes,
        &mut items,
        &items_by_id,
        &detected_projects,
        &mut sensitive_inside,
    );

    // Build RuleGroups from classified Items (one group per rule_id with matches).
    let rule_meta: HashMap<&str, &crate::rules::model::Rule> = classifier
        .rules()
        .iter()
        .map(|cr| (cr.rule.id.as_str(), &cr.rule))
        .collect();

    let mut group_agg: HashMap<String, (u64, u64)> = HashMap::new();
    for item in &items {
        if let Some(ref rid) = item.rule_id {
            let entry = group_agg.entry(rid.clone()).or_insert((0, 0));
            entry.0 += 1;
            entry.1 = entry.1.saturating_add(item.size_on_disk);
        }
    }

    // Non-overlapping safety tally (HashSet ancestor lookup, not items x items); any bytes not
    // covered by items default to Review (Unknown = Review).
    let by_safety = tally_by_safety(&items, total_on_disk);
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }

    let mut rule_groups: Vec<RuleGroup> = group_agg
        .into_iter()
        .filter_map(|(rule_id, (item_count, total_on_disk))| {
            let r = rule_meta.get(rule_id.as_str())?;
            Some(RuleGroup {
                rule_id,
                title: r.title.clone(),
                safety: r.safety.to_safety().unwrap_or(Safety::Review),
                category: Category::from(r.category),
                item_count,
                total_on_disk,
                why: r.why.clone(),
                impact: r.impact.clone(),
                undo: r.undo.clone(),
                close_apps: r.close_apps.clone(),
                command: r.command.clone(),
                action: r.action.as_str().to_string(),
                requires_admin: r.requires_admin,
            })
        })
        .collect();
    rule_groups.sort_by_key(|g| std::cmp::Reverse(g.total_on_disk));

    let top_candidates = compute_top_folders(&nodes);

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

    let reclaimable_bytes = by_safety.safe + by_safety.rebuildable;

    let summary = ScanSummary {
        scan_id,
        roots: summary_roots,
        mode,
        total_files,
        total_dirs,
        total_bytes,
        total_on_disk,
        access_denied_count,
        elapsed_ms: started.elapsed().as_millis() as u64,
        finished_at,
        reclaimable_bytes,
        by_safety,
        by_category,
        top_folders: top_candidates,
        large_files_count,
        large_files_bytes,
    };

    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    Ok(Some(ScanResult {
        summary,
        nodes,
        root_ids,
        items,
        items_by_id,
        rule_groups,
        projects: Mutex::new(detected_projects),
        git_checked: AtomicBool::new(false),
    }))
}
