use tauri::State;

use crate::commands::run_blocking;
use crate::error::AppError;
use crate::models::AppSettings;
use crate::platform::folder_picker;
use crate::state::AppState;

const SETTINGS_KEY: &str = "app_settings";

pub fn read_settings_from_state(state: &AppState) -> AppSettings {
    let Ok(db) = state.db.lock() else {
        return AppSettings::default();
    };
    match db.get_setting(SETTINGS_KEY) {
        Ok(Some(raw)) => serde_json::from_str(&raw).unwrap_or_default(),
        _ => AppSettings::default(),
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, AppError> {
    Ok(read_settings_from_state(&state))
}

/// Shows the Windows folder window; `None` when the user cancels.
#[tauri::command]
pub async fn pick_folder(window: tauri::WebviewWindow) -> Result<Option<String>, AppError> {
    let owner = window.hwnd().ok().map(|h| h.0 as isize);
    run_blocking(move || {
        Ok(folder_picker::pick_folder(owner)
            .map(|p| p.to_string_lossy().to_string())
            .filter(|p| !p.is_empty()))
    })
    .await
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<(), AppError> {
    let json = serde_json::to_string(&settings)
        .map_err(|e| AppError::Internal(format!("Serialize settings failed: {e}")))?;
    let db = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock poisoned: {e}")))?;
    db.set_setting(SETTINGS_KEY, &json)
}
