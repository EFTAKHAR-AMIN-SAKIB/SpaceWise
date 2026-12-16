use std::collections::HashSet;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, State};

use crate::cleaner::backup::create_backup_zip;
use crate::cleaner::commands_runner::run_allowlisted_command;
use crate::cleaner::executor::execute_plan;
use crate::cleaner::preflight::run_preflight;
use crate::error::AppError;
use crate::models::{CleanMode, CleanResult, CommandRunResult, PreflightReport};
use crate::state::AppState;

#[tauri::command]
pub fn preflight_clean(
    state: State<'_, AppState>,
    scan_id: String,
    item_ids: Vec<u64>,
    confirmed_overrides: Vec<u64>,
) -> Result<PreflightReport, AppError> {
    let scan = {
        let guard = state
            .scans
            .lock()
            .map_err(|e| AppError::Internal(format!("Scan lock poisoned: {e}")))?;
        guard
            .get(&scan_id)
            .cloned()
            .ok_or(AppError::ScanNotFound(scan_id))?
    };

    let (report, plan) = run_preflight(
        &scan,
        &item_ids,
        &confirmed_overrides,
        state.sandbox_mode,
    )?;

    if let Ok(mut plans) = state.plans.lock() {
        plans.clear();
        plans.insert(plan.plan_id.clone(), plan);
    }

    Ok(report)
}

#[tauri::command]
pub fn execute_clean(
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

    let result = execute_plan(&plan, mode, state.sandbox_mode, |progress| {
        let _ = app.emit("clean://progress", progress);
    });

    // Immediately prune successfully cleaned items from the cached scan so UI refreshes cleanly
    let cleaned_ids: HashSet<u64> = result
        .outcomes
        .iter()
        .filter(|o| o.status == "cleaned")
        .map(|o| o.item_id)
        .collect();

    if !cleaned_ids.is_empty() {
        if let Ok(mut scans) = state.scans.lock() {
            if let Some(old_scan) = scans.get(&plan.scan_id).cloned() {
                let updated = Arc::new(old_scan.without_cleaned_items(&cleaned_ids));
                scans.insert(plan.scan_id.clone(), updated);
            }
        }
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    if let Ok(db) = state.db.lock() {
        let _ = db.record_history_run(&result.run_id, ts, &result.outcomes);
    }

    Ok(result)
}

#[tauri::command]
pub fn backup_items(
    state: State<'_, AppState>,
    scan_id: String,
    item_ids: Vec<u64>,
    dest_folder: Option<String>,
) -> Result<String, AppError> {
    let scan = {
        let guard = state
            .scans
            .lock()
            .map_err(|e| AppError::Internal(format!("Scan lock poisoned: {e}")))?;
        guard
            .get(&scan_id)
            .cloned()
            .ok_or(AppError::ScanNotFound(scan_id))?
    };

    create_backup_zip(&scan, &item_ids, dest_folder.as_deref(), state.sandbox_mode)
}

#[tauri::command]
pub fn run_official_command(command: String) -> Result<CommandRunResult, AppError> {
    run_allowlisted_command(&command)
}
