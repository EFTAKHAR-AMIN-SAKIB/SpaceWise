//! Removes chosen leftovers — Recycle Bin only, after re-checking every safety rule.

use std::collections::HashSet;
use std::path::Path;

use crate::apps::classify::normalize_token;
use crate::apps::leftovers::{claimed_by_other, current_safety, other_app_claims, LeftoverContext};
use crate::apps::model::{LeftoverCleanResult, LeftoverOutcome, LeftoverRecord};
use crate::apps::usage::is_inside;
use crate::cleaner::executor::describe_trash_error;
use crate::cleaner::preflight::stricter_safety;
use crate::models::{CleanItemOutcome, Safety};
use crate::rules::paths::normalize_path;
use crate::sandbox::is_inside_sandbox;

/// Moves a path to the Recycle Bin. Never falls back to permanent delete.
pub fn recycle(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| describe_trash_error(&e))
}

pub struct DeleteRequest<'a> {
    pub ids: &'a [u32],
    /// Not-recommended leftovers the user confirmed in the override dialog.
    pub override_ids: &'a [u32],
    pub sandbox_mode: bool,
    pub sandbox_root: &'a Path,
    pub history_tag: &'a str,
    /// SpaceWise is running as administrator (all-users folders usually need it).
    pub elevated: bool,
}

/// Moves the chosen leftovers to the Recycle Bin after re-checking every safety rule.
/// Never deletes permanently and never falls back to permanent delete.
/// `remove` is the actual removal step: the Recycle Bin in the app ([`recycle`]); tests pass a
/// sandbox-only remover so they don't fill the real Recycle Bin.
pub fn delete_leftovers(
    records: &[LeftoverRecord],
    req: &DeleteRequest<'_>,
    ctx: &LeftoverContext<'_>,
    remove: &dyn Fn(&Path) -> Result<(), String>,
) -> (LeftoverCleanResult, Vec<CleanItemOutcome>) {
    let others = other_app_claims(ctx.other_apps);
    let wanted: HashSet<u32> = req.ids.iter().copied().collect();
    let confirmed: HashSet<u32> = req.override_ids.iter().copied().collect();

    let mut result = LeftoverCleanResult {
        cleaned_count: 0,
        skipped_count: 0,
        freed_bytes: 0,
        outcomes: Vec::new(),
    };
    let mut history: Vec<CleanItemOutcome> = Vec::new();

    for rec in records.iter().filter(|r| wanted.contains(&r.dto.id)) {
        let path = &rec.path;
        let norm = normalize_path(path);
        // Folders match by full name, shortcut files by name without ".lnk".
        let name_part = if rec.dto.is_dir {
            path.file_name()
        } else {
            path.file_stem()
        };
        let token = name_part
            .map(|n| normalize_token(&n.to_string_lossy()))
            .unwrap_or_default();

        let ps = current_safety(path, rec.dto.is_dir, ctx);
        let safety = stricter_safety(ps.safety, rec.dto.safety);

        let blocked: Option<String> =
            if req.sandbox_mode && !is_inside_sandbox(path, req.sandbox_root) {
                Some("Blocked by Sandbox Mode.".into())
            } else if std::fs::symlink_metadata(path).is_err() {
                Some("It's already gone — it was moved or deleted outside SpaceWise.".into())
            } else if safety == Safety::Locked {
                Some(
                    ps.lock_reason
                        .unwrap_or_else(|| "Locked — SpaceWise never deletes this.".into()),
                )
            } else if safety == Safety::NotRecommended && !confirmed.contains(&rec.dto.id) {
                Some("Not recommended — it needs your typed confirmation first.".into())
            } else if claimed_by_other(&norm, &token, &others) {
                Some("Another installed app uses this folder, so it was kept.".into())
            } else if ctx.running.iter().any(|r| is_inside(&r.path_norm, &norm)) {
                Some("A running program is using it. Close that program and try again.".into())
            } else {
                None
            };

        let outcome_reason = match blocked {
            Some(reason) => Err(reason),
            None => remove(path).map_err(|e| {
                if ps.all_users && !req.elevated {
                    format!("{e} Windows protects this all-users folder: restart SpaceWise as administrator (right-click → Run as administrator) and try again.")
                } else {
                    e
                }
            }),
        };

        let (status, reason) = match outcome_reason {
            Ok(()) => {
                result.cleaned_count += 1;
                result.freed_bytes = result.freed_bytes.saturating_add(rec.dto.size_bytes);
                ("cleaned", None)
            }
            Err(reason) => {
                result.skipped_count += 1;
                ("skipped", Some(reason))
            }
        };
        result.outcomes.push(LeftoverOutcome {
            id: rec.dto.id,
            path: rec.dto.path.clone(),
            size_bytes: rec.dto.size_bytes,
            status: status.into(),
            reason: reason.clone(),
        });
        history.push(CleanItemOutcome {
            item_id: u64::from(rec.dto.id),
            path: rec.dto.path.clone(),
            size_on_disk: rec.dto.size_bytes,
            safety,
            method: if status == "cleaned" {
                "recycle".into()
            } else {
                "blocked".into()
            },
            status: status.into(),
            reason,
            rule_id: Some(req.history_tag.to_string()),
        });
    }
    (result, history)
}
