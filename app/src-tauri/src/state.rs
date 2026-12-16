/// Global application state shared across Tauri commands.
#[derive(Debug, Clone)]
pub struct AppState {
    pub sandbox_mode: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            sandbox_mode: cfg!(debug_assertions),
        }
    }
}
