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
    let mut seen_ids: HashSet<u64> = HashSet::new();

    let mut ok: Vec<PreflightItem> = Vec::new();
    let mut overrides: Vec<PreflightItem> = Vec::new();
    let mut blocked: Vec<BlockedItem> = Vec::new();
    let mut entries: Vec<PlannedEntry> = Vec::new();
    let mut total_bytes: u64 = 0;

    let mut cloud_item_ids: Vec<u64> = Vec::new();
    let mut running_app_map: HashMap<String, Vec<u64>> = HashMap::new();

    for &item_id in item_ids {
        if !seen_ids.insert(item_id) {
            continue;
        }

        let (name, path_str, is_dir, size_on_disk, cloud_synced) =
            if let Some(&idx) = scan.items_by_id.get(&item_id) {
                let it = &scan.items[idx];
                (
                    it.name.clone(),
                    it.path.clone(),
                    it.is_dir,
                    it.size_on_disk,
                    it.flags.cloud_synced,
                )
            } else if let Some(node) = scan.nodes.iter().find(|n| n.id == item_id) {
                (
                    node.name.clone(),
                    node.path.clone(),
                    node.is_dir,
                    node.size_on_disk,
                    node.flags.cloud_synced,
                )
            } else {
                blocked.push(BlockedItem {
                    item_id,
                    name: format!("Item #{item_id}"),
                    path: String::new(),
                    safety: Safety::Review,
                    reason: "Item was not found in the active scan.".to_string(),
                });
                continue;
            };

        let path = PathBuf::from(&path_str);
        if !path.exists() {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::Review,
                reason: "File or folder no longer exists on disk.".to_string(),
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
        if clf.safety == Safety::Locked {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::Locked,
                reason: "Windows needs this to run. SpaceWise never deletes it.".to_string(),
            });
            continue;
        }

        if clf.safety == Safety::NotRecommended && !override_set.contains(&item_id) {
            blocked.push(BlockedItem {
                item_id,
                name,
                path: path_str,
                safety: Safety::NotRecommended,
                reason: "Not recommended — requires your explicit DELETE override confirmation."
                    .to_string(),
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
                        safety: clf.safety,
                        reason: format!("Close {running_app} first before cleaning this item."),
                    });
                    continue;
                }
            }
        }

        if cloud_synced {
            cloud_item_ids.push(item_id);
        }

        let is_override = clf.safety == Safety::NotRecommended;
        let impact = matched_rule.map(|r| r.impact.clone());
        total_bytes = total_bytes.saturating_add(size_on_disk);

        let dto = PreflightItem {
            item_id,
            name: name.clone(),
            path: path_str,
            size_on_disk,
            safety: clf.safety,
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
            safety: clf.safety,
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
