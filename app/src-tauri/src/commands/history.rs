use tauri::State;

use crate::commands::run_blocking;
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
