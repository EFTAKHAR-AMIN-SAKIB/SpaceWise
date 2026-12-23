use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

use crate::commands::settings::read_settings_from_state;
use crate::error::AppError;
use crate::models::{ScanGrowth, ScanMode};
use crate::sandbox::{build_sandbox_fixture, default_sandbox_root};
use crate::scanner::growth::{compare, snapshot_key, take_snapshot, Snapshot};
use crate::scanner::tree::ScanResult;
use crate::scanner::walker::run_scan_sync_with_exclusions;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct ScanErrorPayload {
    pub scan_id: String,
    pub message: String,
}

#[tauri::command]
pub fn start_scan(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: ScanMode,
    roots: Vec<String>,
) -> Result<String, AppError> {
    let scan_id = Uuid::new_v4().to_string();
    let cancel_flag = Arc::new(AtomicBool::new(false));

    if let Ok(mut flags) = state.cancel_flags.lock() {
        flags.insert(scan_id.clone(), Arc::clone(&cancel_flag));
    }

    let excluded = read_settings_from_state(&state).excluded_folders;
    let id_clone = scan_id.clone();
    std::thread::spawn(move || {
        let app_for_progress = app.clone();
        let res = run_scan_sync_with_exclusions(
            id_clone.clone(),
            mode,
            roots,
            &excluded,
            cancel_flag,
            move |prog| {
                let _ = app_for_progress.emit("scan://progress", prog);
            },
        );

        let app_state = app.state::<AppState>();
        if let Ok(mut flags) = app_state.cancel_flags.lock() {
            flags.remove(&id_clone);
        }

        match res {
            Ok(Some(scan_result)) => {
                let summary = scan_result.summary.clone();
                let growth = compare_with_last_scan(&app_state, &scan_result, mode, &excluded)
                    .map(|g| (id_clone.clone(), g));
                if let Ok(mut slot) = app_state.growth.lock() {
                    *slot = growth;
                }
                if let Ok(mut scans) = app_state.scans.lock() {
                    scans.clear(); // Keep only latest scan in memory to bound RAM
                    scans.insert(id_clone.clone(), Arc::new(scan_result));
                }
                let _ = app.emit("scan://done", summary);
            }
            Ok(None) => {
                let _ = app.emit("scan://cancelled", id_clone);
            }
            Err(err) => {
                let _ = app.emit(
                    "scan://error",
                    ScanErrorPayload {
                        scan_id: id_clone,
                        message: err.to_string(),
                    },
                );
            }
        }
    });

    Ok(scan_id)
}

/// Compares with an earlier scan of the same places and remembers this one. Best effort: a
/// database problem only means there is no comparison.
fn compare_with_last_scan(
    state: &AppState,
    scan: &ScanResult,
    mode: ScanMode,
    excluded: &[String],
) -> Option<ScanGrowth> {
    let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()?;
    let key = snapshot_key(mode, &scan.summary.roots, excluded);
    let data = serde_json::to_string(&take_snapshot(scan)).ok()?;
    let baseline = {
        let db = state.db.lock().ok()?;
        let baseline = db.baseline_snapshot(&key, now).ok().flatten();
        let _ = db.save_snapshot(&key, now, &data);
        baseline
    };
    let (since, raw) = baseline?;
    let before: Snapshot = serde_json::from_str(&raw).ok()?;
    Some(compare(&before, since, scan))
}

/// "What grew?" for a scan; `None` when there is no earlier scan to compare with.
#[tauri::command]
pub fn get_scan_growth(state: State<'_, AppState>, scan_id: String) -> Option<ScanGrowth> {
    let slot = state.growth.lock().ok()?;
    slot.as_ref().filter(|(id, _)| *id == scan_id).map(|(_, g)| g.clone())
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>, scan_id: String) -> Result<(), AppError> {
    if let Ok(flags) = state.cancel_flags.lock() {
        if let Some(flag) = flags.get(&scan_id) {
            flag.store(true, Ordering::Relaxed);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn scan_sandbox(app: AppHandle, state: State<'_, AppState>) -> Result<String, AppError> {
    if !state.sandbox_mode {
        return Err(AppError::InvalidInput(
            "Sandbox scanning is only available when sandbox mode is enabled".to_string(),
        ));
    }
    let sb = default_sandbox_root();
    if !sb.join("FakeProfile").exists() {
        build_sandbox_fixture(&sb)?;
    }
    start_scan(
        app,
        state,
        ScanMode::Full,
        vec![sb.to_string_lossy().to_string()],
    )
}
