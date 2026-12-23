use std::sync::MutexGuard;

use tauri::{AppHandle, Manager, State};

use crate::cleaner::restore::restore_from_bin;
use crate::commands::run_blocking;
use crate::db::Database;
use crate::error::AppError;
use crate::models::{HistoryRunDto, RecycleBinInfo};
use crate::platform::windows::{empty_recycle_bin as empty_bin, open_recycle_bin as open_bin, query_recycle_bin};
use crate::state::AppState;

#[tauri::command]
pub fn get_history(state: State<'_, AppState>) -> Result<Vec<HistoryRunDto>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock poisoned: {e}")))?;
    db.list_history_runs(50)
}

fn lock_db(state: &AppState) -> Result<MutexGuard<'_, Database>, AppError> {
    state
        .db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock poisoned: {e}")))
}

/// Puts one cleaned item back from the Recycle Bin. The UI sends only the history row id.
#[tauri::command]
pub async fn restore_history_item(app: AppHandle, item_id: i64) -> Result<(), AppError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        let row = lock_db(&state)?.restorable_item(item_id)?;
        let Some((path, ts)) = row else {
            return Err(AppError::InvalidInput("This item can't be restored.".into()));
        };
        restore_from_bin(&path, ts, state.sandbox_mode)?;
        let result = lock_db(&state)?.mark_restored(item_id);
        result
    })
    .await
}

#[tauri::command]
pub fn get_recycle_bin_info() -> Result<RecycleBinInfo, AppError> {
    query_recycle_bin()
}

#[tauri::command]
pub async fn empty_recycle_bin() -> Result<(), AppError> {
    run_blocking(empty_bin).await
}

#[tauri::command]
pub fn open_recycle_bin() -> Result<(), AppError> {
    open_bin()
}
