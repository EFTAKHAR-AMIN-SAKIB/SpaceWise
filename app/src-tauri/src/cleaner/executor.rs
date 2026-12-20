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

        // Re-check existence right before touching disk.
        let op_res = if std::fs::symlink_metadata(&entry.path).is_err() {
            Err(friendly_reason("", Some(2)))
        } else if use_permanent {
            permanent_delete(&entry.path, entry.is_dir)
        } else {
            // Never silently fall back to permanent delete if trash::delete fails!
            trash::delete(&entry.path).map_err(|e| describe_trash_error(&e))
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
        fs::remove_dir_all(path).map_err(|e| describe_io_error(&e))
    } else {
        fs::remove_file(path).map_err(|e| describe_io_error(&e))
    }
}

/// Turns a raw OS / Recycle Bin error into a plain-English sentence for the user.
/// The raw text is appended in parentheses only when it adds information.
pub fn friendly_reason(raw: &str, os_code: Option<i32>) -> String {
    let lower = raw.to_lowercase();
    // Win32 codes may arrive bare (io::Error) or wrapped as HRESULT 0x8007xxxx (trash/COM).
    let win32 = os_code.map(|c| {
        let u = c as u32;
        if (u & 0xFFFF_0000) == 0x8007_0000 {
            u & 0xFFFF
        } else {
            u
        }
    });

    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));

    let friendly = if matches!(win32, Some(32 | 33))
        || has(&["in use by another process", "being used by another process", "sharing violation", "lock violation"])
    {
        Some("The file is in use by another app. Close that app and try again.")
    } else if has(&["too large for the recycle bin", "recycle bin is not available"]) {
        Some("It is too large for the Recycle Bin (or the drive has no Recycle Bin), so nothing was deleted.")
    } else if matches!(win32, Some(206))
        || has(&["path is too long", "too deep", "filename or extension is too long", "path too long"])
    {
        Some("The path is too long for Windows to move it to the Recycle Bin.")
    } else if matches!(win32, Some(5))
        || has(&["access is denied", "access denied", "permission denied", "requires elevation", "read-only"])
    {
        Some("Access denied — try running SpaceWise as administrator.")
    } else if matches!(win32, Some(2 | 3))
        || has(&["cannot find the file", "cannot find the path", "does not exist", "not found", "no such file"])
    {
        Some("It's already gone — it was moved or deleted outside SpaceWise.")
    } else {
        None
    };

    match friendly {
        // The friendly sentence says it all; the raw text (with path + hex code) adds noise.
        Some(msg) => msg.to_string(),
        None if raw.trim().is_empty() => "Could not remove this item.".to_string(),
        None => format!("Could not remove this item ({}).", raw.trim()),
    }
}

pub fn describe_trash_error(err: &trash::Error) -> String {
    match err {
        trash::Error::Os { code, description } => friendly_reason(description, Some(*code)),
        trash::Error::CouldNotAccess { target } => {
            friendly_reason(&format!("could not access {target}: access denied or not found"), None)
        }
        trash::Error::CanonicalizePath { .. } => friendly_reason("not found", Some(2)),
        other => friendly_reason(&other.to_string(), None),
    }
}

fn describe_io_error(err: &std::io::Error) -> String {
    friendly_reason(&err.to_string(), err.raw_os_error())
}

#[cfg(test)]
mod tests {
    use super::friendly_reason;

    #[test]
    fn test_friendly_reasons() {
        assert!(friendly_reason("x", Some(0x8007_0020_u32 as i32)).contains("in use by another app"));
        assert!(friendly_reason("windows error: C:\\a: the source is in use by another process (0x80270022)", Some(0x8027_0022_u32 as i32))
            .contains("in use by another app"));
        assert!(friendly_reason("Access is denied. (os error 5)", Some(5)).contains("administrator"));
        assert!(friendly_reason("windows error: C:\\big: the item is too large for the Recycle Bin (0x80270020)", None)
            .contains("nothing was deleted"));
        assert!(friendly_reason("", Some(2)).contains("already gone"));
        assert!(friendly_reason("boom", Some(206)).contains("too long"));
        let unknown = friendly_reason("weird failure 123", None);
        assert!(unknown.contains("weird failure 123"));
    }
}
