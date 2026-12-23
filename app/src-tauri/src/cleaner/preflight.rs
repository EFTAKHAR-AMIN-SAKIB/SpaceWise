use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use uuid::Uuid;

use crate::error::AppError;
use crate::models::{BlockedItem, CleanWarning, PreflightItem, PreflightReport, Safety};
use crate::platform::windows::{find_running_app, get_running_process_names, is_dir_reparse_point};
use crate::rules::classify::Classifier;
use crate::rules::loader::load_default_rules;
use crate::rules::paths::PathResolver;
use crate::sandbox::{default_sandbox_root, is_inside_sandbox};
use crate::scanner::contained::find_sensitive_inside;
use crate::scanner::tree::ScanResult;

#[derive(Debug, Clone)]
pub struct PlannedEntry {
    pub item_id: u64,
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_on_disk: u64,
    pub safety: Safety,
    pub rule_id: Option<String>,
    pub is_override: bool,
}

#[derive(Debug, Clone)]
pub struct CleanPlan {
    pub plan_id: String,
    pub scan_id: String,
    pub entries: Vec<PlannedEntry>,
    pub resolver: PathResolver,
}

fn resolver_for_scan(scan: &ScanResult) -> PathResolver {
    let sb = default_sandbox_root();
    if !scan.summary.roots.is_empty()
        && scan
            .summary
            .roots
            .iter()
            .all(|r| is_inside_sandbox(Path::new(r), &sb))
    {
        if scan.summary.roots.len() == 1 && Path::new(&scan.summary.roots[0]).join("FakeProfile").exists() {
            return PathResolver::for_sandbox(Path::new(&scan.summary.roots[0]));
        }
        return PathResolver::for_sandbox(&sb);
    }
    PathResolver::for_system()
}

/// Strictness order used to combine scan-time and fresh classification:
/// Safe < Rebuildable < Review < NotRecommended < Locked.
pub fn safety_strictness(s: Safety) -> u8 {
    match s {
        Safety::Safe => 0,
        Safety::Rebuildable => 1,
        Safety::Review => 2,
        Safety::NotRecommended => 3,
        Safety::Locked => 4,
    }
}

/// Returns the stricter of two safety levels.
pub fn stricter_safety(a: Safety, b: Safety) -> Safety {
    if safety_strictness(b) > safety_strictness(a) {
        b
    } else {
        a
    }
}

struct Candidate {
    item_id: u64,
    name: String,
    path_str: String,
    is_dir: bool,
    size_on_disk: u64,
    cloud_synced: bool,
    scan_safety: Safety,
}

/// Resolves selected ids against the scan. `Err(id)` = not found in the scan.
fn resolve_candidates(scan: &ScanResult, item_ids: &[u64]) -> Vec<Result<Candidate, u64>> {
    let mut node_index: Option<HashMap<u64, usize>> = None;
    let mut seen: HashSet<u64> = HashSet::new();
    let mut out = Vec::with_capacity(item_ids.len());
    for &item_id in item_ids {
        if !seen.insert(item_id) {
            continue;
        }
        if let Some(&idx) = scan.items_by_id.get(&item_id) {
            let it = &scan.items[idx];
            out.push(Ok(Candidate {
                item_id,
                name: it.name.clone(),
                path_str: it.path.clone(),
                is_dir: it.is_dir,
                size_on_disk: it.size_on_disk,
                cloud_synced: it.flags.cloud_synced,
                scan_safety: it.safety,
            }));
            continue;
        }
        let index = node_index.get_or_insert_with(|| {
            scan.nodes
                .iter()
                .enumerate()
                .map(|(i, n)| (n.id, i))
                .collect()
        });
        match index.get(&item_id).map(|&i| &scan.nodes[i]) {
            Some(node) => out.push(Ok(Candidate {
                item_id,
                name: node.name.clone(),
                path_str: node.path.clone(),
                is_dir: node.is_dir,
                size_on_disk: node.size_on_disk,
                cloud_synced: node.flags.cloud_synced,
                scan_safety: node.safety,
            })),
            None => out.push(Err(item_id)),
        }
    }
    out
}

/// Drops selections that are inside another selected folder (the folder already covers them),
/// so totals are not double counted and no bogus "no longer exists" failure appears later.
fn drop_nested_selections(candidates: Vec<Result<Candidate, u64>>) -> Vec<Result<Candidate, u64>> {
    let mut order: Vec<(usize, String, bool)> = candidates
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            c.as_ref()
                .ok()
                .map(|c| (i, c.path_str.trim_end_matches('\\').to_lowercase(), c.is_dir))
        })
        .collect();
    order.sort_by_key(|(_, p, _)| p.len());

    let mut kept_paths: HashSet<String> = HashSet::new();
    let mut kept_dirs: HashSet<String> = HashSet::new();
    let mut dropped: HashSet<usize> = HashSet::new();
    for (i, path, is_dir) in order {
        let covered = kept_paths.contains(&path)
            || Path::new(&path)
                .ancestors()
                .skip(1)
                .any(|a| kept_dirs.contains(a.to_string_lossy().trim_end_matches('\\')));
        if covered {
            dropped.insert(i);
            continue;
        }
        if is_dir {
            kept_dirs.insert(path.clone());
        }
        kept_paths.insert(path);
    }

    candidates
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !dropped.contains(i))
        .map(|(_, c)| c)
        .collect()
}

pub fn run_preflight(
    scan: &ScanResult,
    item_ids: &[u64],
    confirmed_overrides: &[u64],
    sandbox_mode: bool,
) -> Result<(PreflightReport, CleanPlan), AppError> {
    let resolver = resolver_for_scan(scan);
    let rules = load_default_rules()?;
    let rule_map: HashMap<String, _> = rules.iter().map(|r| (r.id.clone(), r.clone())).collect();
    let classifier = Classifier::new(resolver.clone(), rules);
    let running_procs = get_running_process_names();
    let sandbox_root = default_sandbox_root();

    let override_set: HashSet<u64> = confirmed_overrides.iter().copied().collect();

    let mut ok: Vec<PreflightItem> = Vec::new();
    let mut overrides: Vec<PreflightItem> = Vec::new();
    let mut blocked: Vec<BlockedItem> = Vec::new();
    let mut entries: Vec<PlannedEntry> = Vec::new();
    let mut total_bytes: u64 = 0;

    let mut cloud_item_ids: Vec<u64> = Vec::new();
    let mut running_app_map: HashMap<String, Vec<u64>> = HashMap::new();

    let candidates = drop_nested_selections(resolve_candidates(scan, item_ids));

    for candidate in candidates {
        let Candidate {
            item_id,
            name,
            path_str,
            is_dir,
            size_on_disk,
            cloud_synced,
            scan_safety,
        } = match candidate {
            Ok(c) => c,
            Err(item_id) => {
                blocked.push(BlockedItem {
                    item_id,
                    name: format!("Item #{item_id}"),
                    path: String::new(),
                    safety: Safety::Review,
                    reason: "This item is not in the current scan. Please run a new scan."
                        .to_string(),
                });
                continue;
            }
        };

        let path = PathBuf::from(&path_str);
        if std::fs::symlink_metadata(&path).is_err() {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: scan_safety,
                reason: "It's already gone — it was moved or deleted outside SpaceWise."
                    .to_string(),
            });
            continue;
        }

        if sandbox_mode && !is_inside_sandbox(&path, &sandbox_root) {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::Locked,
                reason: r"Blocked by Sandbox Mode (outside %TEMP%\spacewise-sandbox).".to_string(),
            });
            continue;
        }

        let is_reparse = is_dir_reparse_point(&path);
        if let Some(lock_reason) = classifier.guard().is_locked(&path, is_reparse) {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::Locked,
                reason: lock_reason.to_string(),
            });
            continue;
        }

        let modified_ms = std::fs::metadata(&path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|st| st.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        let clf = classifier.classify_path(&path, is_dir, modified_ms, is_reparse, false);
        // The fresh classification has no ancestor context (e.g. a file inside a Not-recommended
        // folder). Never let preflight be more permissive than the scan: take the stricter one.
        let mut safety = stricter_safety(scan_safety, clf.safety);
        // Deleting a folder deletes everything in it: look inside once more, live.
        let sensitive = (is_dir && safety == Safety::Review)
            .then(|| find_sensitive_inside(&path, &classifier))
            .flatten();
        if sensitive.is_some() {
            safety = Safety::NotRecommended;
        }

        if safety == Safety::Locked {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::Locked,
                reason: "Windows needs this to run. SpaceWise never deletes it.".to_string(),
            });
            continue;
        }

        if safety == Safety::NotRecommended && !override_set.contains(&item_id) {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::NotRecommended,
                reason: match &sensitive {
                    Some(p) => format!(
                        "Not recommended — this folder contains {}. Run a new scan, then confirm with DELETE if you still want to remove it.",
                        p.display()
                    ),
                    None => "Not recommended — requires your explicit DELETE override confirmation."
                        .to_string(),
                },
            });
            continue;
        }

        let matched_rule = clf.rule_id.as_ref().and_then(|id| rule_map.get(id));
        if let Some(rule) = matched_rule {
            if !rule.close_apps.is_empty() {
                let refs: Vec<&str> = rule.close_apps.iter().map(String::as_str).collect();
                if let Some(running_app) = find_running_app(&refs, &running_procs) {
                    running_app_map
                        .entry(running_app.clone())
                        .or_default()
                        .push(item_id);
                    blocked.push(BlockedItem {
                        item_id,
                        name,
                        path: path_str,
                        safety,
                        reason: format!("Close {running_app} first before cleaning this item."),
                    });
                    continue;
                }
            }
        }

        if cloud_synced {
            cloud_item_ids.push(item_id);
        }

        let is_override = safety == Safety::NotRecommended;
        let impact = matched_rule.map(|r| r.impact.clone()).or_else(|| {
            is_override.then(|| {
                "This is, contains, or belongs to something SpaceWise doesn't recommend deleting \
                 (project code, keys, or app data). Removing it may break the app or project."
                    .to_string()
            })
        });
        total_bytes = total_bytes.saturating_add(size_on_disk);

        let dto = PreflightItem {
            item_id,
            name: name.clone(),
            path: path_str,
            size_on_disk,
            safety,
            rule_id: clf.rule_id.clone(),
            is_override,
            impact,
        };

        if is_override {
            overrides.push(dto);
        } else {
            ok.push(dto);
        }

        entries.push(PlannedEntry {
            item_id,
            name,
            path,
            is_dir,
            size_on_disk,
            safety,
            rule_id: clf.rule_id,
            is_override,
        });
    }
    let mut warnings = Vec::new();
    for (app, ids) in running_app_map {
        warnings.push(CleanWarning {
            kind: "running_app".to_string(),
            message: format!("{app} is currently running — close it to clean its cache."),
            item_ids: ids,
        });
    }
    if !cloud_item_ids.is_empty() {
        warnings.push(CleanWarning {
            kind: "cloud_sync".to_string(),
            message: "Some selected items are synced to OneDrive/cloud — deleting here deletes them in the cloud too.".to_string(),
            item_ids: cloud_item_ids,
        });
    }

    let plan_id = Uuid::new_v4().to_string();
    let report = PreflightReport {
        plan_id: plan_id.clone(),
        ok,
        overrides,
        blocked,
        warnings,
        total_bytes,
        sandbox_mode,
    };
    let plan = CleanPlan {
        plan_id,
        scan_id: scan.summary.scan_id.clone(),
        entries,
        resolver,
    };

    Ok((report, plan))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Category;
    use crate::scanner::tree::test_support::{item_from, node, scan, summary};
    use std::fs;

    #[test]
    fn test_inherited_not_recommended_needs_override_and_nested_selection_dropped() {
        let root = default_sandbox_root().join("preflight-inherit-test");
        let _ = fs::remove_dir_all(&root);
        let proj = root.join(r"FakeProfile\Documents\proj");
        fs::create_dir_all(&proj).expect("create fixture");
        let file = proj.join("notes.txt");
        fs::write(&file, vec![7u8; 2048]).expect("write fixture");

        let root_s = root.to_string_lossy().to_string();
        let proj_s = proj.to_string_lossy().to_string();
        let file_s = file.to_string_lossy().to_string();

        // Scan said: folder is Review, the file inside is Not recommended (inherited from context).
        let nodes = vec![
            node(1, None, vec![1], 0, &root_s, true, 2048, 1, Safety::Review),
            node(2, Some(0), vec![2], 1, &proj_s, true, 2048, 1, Safety::Review),
            node(3, Some(1), vec![], 2, &file_s, false, 2048, 1, Safety::NotRecommended),
        ];
        let items = vec![
            item_from(&nodes[1], Safety::Review, Category::Documents, None),
            item_from(&nodes[2], Safety::NotRecommended, Category::Documents, None),
        ];
        let res = scan(summary("pf", vec![root_s.clone()]), nodes, items);

        // 1. Without override: the inherited Not-recommended file is blocked.
        let (r1, p1) = run_preflight(&res, &[3], &[], true).expect("preflight 1");
        assert!(r1.ok.is_empty(), "must not pass without override: {:?}", r1.ok);
        assert!(r1
            .blocked
            .iter()
            .any(|b| b.item_id == 3 && b.safety == Safety::NotRecommended));
        assert!(p1.entries.is_empty());

        // 2. With the confirmed override it is planned as an override (never Safe/permanent).
        let (r2, p2) = run_preflight(&res, &[3], &[3], true).expect("preflight 2");
        assert_eq!(r2.overrides.len(), 1);
        assert!(r2.overrides[0].is_override);
        assert_eq!(r2.overrides[0].safety, Safety::NotRecommended);
        assert!(r2.overrides[0].impact.is_some());
        assert_eq!(p2.entries[0].safety, Safety::NotRecommended);

        // 3. Folder + file inside it: the inner selection is dropped silently, totals not doubled.
        let (r3, p3) = run_preflight(&res, &[3, 2], &[], true).expect("preflight 3");
        assert_eq!(r3.ok.len(), 1);
        assert_eq!(r3.ok[0].item_id, 2);
        assert!(r3.blocked.is_empty(), "nested item must not be reported: {:?}", r3.blocked);
        assert_eq!(r3.total_bytes, 2048);
        assert_eq!(p3.entries.len(), 1);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_stricter_safety_order() {
        assert_eq!(stricter_safety(Safety::Review, Safety::NotRecommended), Safety::NotRecommended);
        assert_eq!(stricter_safety(Safety::NotRecommended, Safety::Safe), Safety::NotRecommended);
        assert_eq!(stricter_safety(Safety::Safe, Safety::Rebuildable), Safety::Rebuildable);
        assert_eq!(stricter_safety(Safety::Locked, Safety::Review), Safety::Locked);
    }
}
