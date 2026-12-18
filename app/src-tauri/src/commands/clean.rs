use std::collections::HashSet;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager, State};

use crate::cleaner::backup::create_backup_zip;
use crate::cleaner::commands_runner::run_allowlisted_command;
use crate::cleaner::executor::execute_plan;
use crate::cleaner::preflight::run_preflight;
use crate::commands::settings::read_settings_from_state;
use crate::commands::{get_scan_arc, run_blocking};
use crate::error::AppError;
use crate::models::{CleanMode, CleanResult, CommandRunResult, PreflightReport};
use crate::state::AppState;

#[tauri::command]
pub async fn preflight_clean(
    state: State<'_, AppState>,
    scan_id: String,
    item_ids: Vec<u64>,
    confirmed_overrides: Vec<u64>,
) -> Result<PreflightReport, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    let sandbox_mode = state.sandbox_mode;

    let (report, plan) = run_blocking(move || {
        run_preflight(&scan, &item_ids, &confirmed_overrides, sandbox_mode)
    })
    .await?;

    if let Ok(mut plans) = state.plans.lock() {
        plans.clear();
        plans.insert(plan.plan_id.clone(), plan);
    }

    Ok(report)
}

/// Decides the effective clean mode. Defense in depth: permanent delete is only honoured when the
/// user turned on the persisted "permanent delete Safe junk" setting (default OFF).
fn effective_clean_mode(requested: CleanMode, permanent_allowed: bool) -> CleanMode {
    if permanent_allowed {
        requested
    } else {
        CleanMode::Recycle
    }
}

#[tauri::command]
pub async fn execute_clean(
    app: AppHandle,
    state: State<'_, AppState>,
    plan_id: String,
    mode: CleanMode,
) -> Result<CleanResult, AppError> {
    let plan = {
        let mut plans = state
            .plans
            .lock()
            .map_err(|e| AppError::Internal(format!("Plans lock poisoned: {e}")))?;
        plans
            .remove(&plan_id)
            .ok_or_else(|| AppError::InvalidInput(format!("Clean plan not found: {plan_id}")))?
    };

    let permanent_allowed = read_settings_from_state(&state).permanent_delete_safe;
    let mode = effective_clean_mode(mode, permanent_allowed);
    let sandbox_mode = state.sandbox_mode;

    run_blocking(move || {
        let emitter = app.clone();
        let result = execute_plan(&plan, mode, sandbox_mode, |progress| {
            let _ = emitter.emit("clean://progress", progress);
        });
        let app_state = app.state::<AppState>();

        // Prune successfully cleaned items from the cached scan so the UI refreshes cleanly.
        // The (potentially heavy) rebuild happens OUTSIDE the scans lock.
        let cleaned_ids: HashSet<u64> = result
            .outcomes
            .iter()
            .filter(|o| o.status == "cleaned")
            .map(|o| o.item_id)
            .collect();

        if !cleaned_ids.is_empty() {
            let old_scan = app_state
                .scans
                .lock()
                .ok()
                .and_then(|scans| scans.get(&plan.scan_id).cloned());
            if let Some(old_scan) = old_scan {
                let updated = Arc::new(old_scan.without_cleaned_items(&cleaned_ids));
                if let Ok(mut scans) = app_state.scans.lock() {
                    // Only replace if no newer scan/clean swapped it in meanwhile.
                    let still_current = scans
                        .get(&plan.scan_id)
                        .is_some_and(|cur| Arc::ptr_eq(cur, &old_scan));
                    if still_current {
                        scans.insert(plan.scan_id.clone(), updated);
                    }
                }
            }
        }

        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        if let Ok(db) = app_state.db.lock() {
            if let Err(e) = db.record_history_run(&result.run_id, ts, &result.outcomes) {
                tracing::warn!("Failed to record clean history: {e}");
            }
        }

        Ok(result)
    })
    .await
}

#[tauri::command]
pub async fn backup_items(
    state: State<'_, AppState>,
    scan_id: String,
    item_ids: Vec<u64>,
    dest_folder: Option<String>,
) -> Result<String, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    let sandbox_mode = state.sandbox_mode;
    run_blocking(move || {
        create_backup_zip(&scan, &item_ids, dest_folder.as_deref(), sandbox_mode)
    })
    .await
}

#[tauri::command]
pub async fn run_official_command(command: String) -> Result<CommandRunResult, AppError> {
    run_blocking(move || run_allowlisted_command(&command)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permanent_mode_forced_to_recycle_when_setting_off() {
        assert_eq!(
            effective_clean_mode(CleanMode::PermanentSafeOnly, false),
            CleanMode::Recycle
        );
        assert_eq!(effective_clean_mode(CleanMode::Recycle, false), CleanMode::Recycle);
        assert_eq!(
            effective_clean_mode(CleanMode::PermanentSafeOnly, true),
            CleanMode::PermanentSafeOnly
        );
    }
}
