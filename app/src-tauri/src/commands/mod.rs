pub mod ai_tools;
pub mod apps;
pub mod uninstall;
pub mod clean;
pub mod drives;
pub mod duplicates;
pub mod history;
pub mod projects;
pub mod results;
pub mod scan;
pub mod settings;
pub mod system;

use std::sync::Arc;

use crate::error::AppError;
use crate::scanner::tree::ScanResult;
use crate::state::AppState;

/// Runs heavy/blocking work off the main (UI) thread so the window never freezes.
pub async fn run_blocking<T, F>(f: F) -> Result<T, AppError>
where
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(AppError::from_join)?
}

/// Clones the cached scan out of state (the lock is held only for the lookup).
pub fn get_scan_arc(state: &AppState, scan_id: &str) -> Result<Arc<ScanResult>, AppError> {
    let guard = state
        .scans
        .lock()
        .map_err(|e| AppError::Internal(format!("Scan lock poisoned: {e}")))?;
    guard
        .get(scan_id)
        .cloned()
        .ok_or_else(|| AppError::ScanNotFound(scan_id.to_string()))
}
