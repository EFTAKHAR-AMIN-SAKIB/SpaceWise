use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::scanner::tree::ScanResult;

/// Global application state shared across Tauri commands.
pub struct AppState {
    pub sandbox_mode: bool,
    pub scans: Mutex<HashMap<String, Arc<ScanResult>>>,
    pub cancel_flags: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            sandbox_mode: cfg!(debug_assertions),
            scans: Mutex::new(HashMap::new()),
            cancel_flags: Mutex::new(HashMap::new()),
        }
    }
}
