pub mod commands;
pub mod error;
pub mod state;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let app_state = AppState::default();
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        sandbox_mode = app_state.sandbox_mode,
        "Starting SpaceWise"
    );

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![commands::system::get_app_info])
        .run(tauri::generate_context!())
        .expect("error while running SpaceWise application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::system::build_app_info;

    #[test]
    fn test_default_state_sandbox_in_debug() {
        let state = AppState::default();
        assert_eq!(state.sandbox_mode, cfg!(debug_assertions));
    }

    #[test]
    fn test_app_info_returns_version() {
        let state = AppState { sandbox_mode: true };
        let info = build_app_info(&state);
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert!(info.sandbox_mode);
    }
}
