use serde::Serialize;
use tauri::State;

use crate::error::AppError;
use crate::platform::windows::open_path_in_explorer;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct AppInfo {
    pub version: String,
    pub sandbox_mode: bool,
}

pub fn build_app_info(state: &AppState) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        sandbox_mode: state.sandbox_mode,
    }
}

#[tauri::command]
pub fn get_app_info(state: State<'_, AppState>) -> AppInfo {
    build_app_info(&state)
}

#[tauri::command]
pub fn open_in_explorer(
    state: State<'_, AppState>,
    scan_id: String,
    item_id: u64,
) -> Result<(), AppError> {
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

    let path = scan
        .resolve_item_path(item_id)
        .ok_or(AppError::ItemNotFound(item_id))?;

    open_path_in_explorer(&path)
}
