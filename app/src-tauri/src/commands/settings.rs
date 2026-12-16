use tauri::State;

use crate::error::AppError;
use crate::models::AppSettings;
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
