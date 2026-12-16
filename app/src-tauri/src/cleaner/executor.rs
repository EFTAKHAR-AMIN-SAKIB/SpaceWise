use std::fs;
use std::path::Path;

use uuid::Uuid;

use crate::cleaner::preflight::CleanPlan;
use crate::models::{CleanItemOutcome, CleanMode, CleanProgress, CleanResult, Safety};
use crate::platform::windows::is_dir_reparse_point;
use crate::rules::guard::HardGuard;
use crate::sandbox::{default_sandbox_root, is_inside_sandbox};

pub fn execute_plan<F>(
    plan: &CleanPlan,
    mode: CleanMode,
    sandbox_mode: bool,
    on_progress: F,
) -> CleanResult
where
    F: Fn(CleanProgress),
{
    let guard = HardGuard::new(plan.resolver.clone());
    let sandbox_root = default_sandbox_root();
    let total = plan.entries.len() as u64;

    let mut outcomes: Vec<CleanItemOutcome> = Vec::with_capacity(plan.entries.len());
    let mut cleaned_count: u64 = 0;
    let mut skipped_count: u64 = 0;
    let mut freed_bytes: u64 = 0;
    let mut recycled_bytes: u64 = 0;
    let mut permanent_bytes: u64 = 0;

    for (idx, entry) in plan.entries.iter().enumerate() {
        let path_str = entry.path.to_string_lossy().to_string();

        // Defense-in-depth re-checks right before touching disk
        if sandbox_mode && !is_inside_sandbox(&entry.path, &sandbox_root) {
            skipped_count += 1;
            outcomes.push(CleanItemOutcome {
                item_id: entry.item_id,
                path: path_str.clone(),
                size_on_disk: entry.size_on_disk,
                safety: entry.safety,
                method: "blocked".to_string(),
                status: "skipped".to_string(),
                reason: Some("Blocked by Sandbox Mode.".to_string()),
                rule_id: entry.rule_id.clone(),
            });
            on_progress(CleanProgress {
                plan_id: plan.plan_id.clone(),
                done: (idx + 1) as u64,
                total,
                current_path: path_str,
                freed_bytes,
            });
            continue;
        }

        let is_reparse = is_dir_reparse_point(&entry.path);
        if let Some(lock_reason) = guard.is_locked(&entry.path, is_reparse) {
            skipped_count += 1;
            outcomes.push(CleanItemOutcome {
                item_id: entry.item_id,
                path: path_str.clone(),
                size_on_disk: entry.size_on_disk,
                safety: Safety::Locked,
                method: "blocked".to_string(),
                status: "skipped".to_string(),
                reason: Some(lock_reason.to_string()),
                rule_id: entry.rule_id.clone(),
            });
            on_progress(CleanProgress {
                plan_id: plan.plan_id.clone(),
                done: (idx + 1) as u64,
                total,
                current_path: path_str,
                freed_bytes,
            });
            continue;
        }

        // Permanent delete ONLY for Safe items when user enabled PermanentSafeOnly.
        // NotRecommended, Rebuildable, and Review ALWAYS go to Recycle Bin.
        let use_permanent = mode == CleanMode::PermanentSafeOnly && entry.safety == Safety::Safe;
        let method_str = if use_permanent { "permanent" } else { "recycle" };

        let op_res = if use_permanent {
            permanent_delete(&entry.path, entry.is_dir)
        } else {
            // Never silently fall back to permanent delete if trash::delete fails!
            trash::delete(&entry.path).map_err(|e| e.to_string())
        };

        match op_res {
            Ok(()) => {
                cleaned_count += 1;
                freed_bytes = freed_bytes.saturating_add(entry.size_on_disk);
                if use_permanent {
                    permanent_bytes = permanent_bytes.saturating_add(entry.size_on_disk);
                } else {
                    recycled_bytes = recycled_bytes.saturating_add(entry.size_on_disk);
                }
                outcomes.push(CleanItemOutcome {
                    item_id: entry.item_id,
                    path: path_str.clone(),
                    size_on_disk: entry.size_on_disk,
                    safety: entry.safety,
                    method: method_str.to_string(),
                    status: "cleaned".to_string(),
                    reason: None,
                    rule_id: entry.rule_id.clone(),
                });
            }
            Err(err_msg) => {
                skipped_count += 1;
                outcomes.push(CleanItemOutcome {
                    item_id: entry.item_id,
                    path: path_str.clone(),
                    size_on_disk: entry.size_on_disk,
                    safety: entry.safety,
                    method: method_str.to_string(),
                    status: "skipped".to_string(),
                    reason: Some(err_msg),
                    rule_id: entry.rule_id.clone(),
                });
            }
        }

        on_progress(CleanProgress {
            plan_id: plan.plan_id.clone(),
            done: (idx + 1) as u64,
            total,
            current_path: path_str,
            freed_bytes,
        });
    }

    CleanResult {
        run_id: Uuid::new_v4().to_string(),
        method: mode,
        cleaned_count,
        skipped_count,
        freed_bytes,
        recycled_bytes,
        permanent_bytes,
        outcomes,
    }
}

fn permanent_delete(path: &Path, is_dir: bool) -> Result<(), String> {
    if is_dir || path.is_dir() {
        fs::remove_dir_all(path).map_err(|e| e.to_string())
    } else {
        fs::remove_file(path).map_err(|e| e.to_string())
    }
}
