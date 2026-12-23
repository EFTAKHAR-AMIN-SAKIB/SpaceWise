use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::apps::AppsState;
use crate::cleaner::preflight::CleanPlan;
use crate::db::Database;
use crate::models::ScanGrowth;
use crate::scanner::tree::ScanResult;

/// Global application state shared across Tauri commands.
pub struct AppState {
    pub sandbox_mode: bool,
    pub scans: Mutex<HashMap<String, Arc<ScanResult>>>,
    pub cancel_flags: Mutex<HashMap<String, Arc<AtomicBool>>>,
    pub plans: Mutex<HashMap<String, CleanPlan>>,
    pub db: Mutex<Database>,
    pub apps: Mutex<AppsState>,
    /// "What grew?" for the latest scan: (scan id, comparison).
    pub growth: Mutex<Option<(String, ScanGrowth)>>,
}

impl Default for AppState {
    fn default() -> Self {
        let db = Database::open_default()
            .or_else(|_| Database::open_in_memory())
            .expect("SQLite database initialization");

        Self {
            sandbox_mode: cfg!(debug_assertions),
            scans: Mutex::new(HashMap::new()),
            cancel_flags: Mutex::new(HashMap::new()),
            plans: Mutex::new(HashMap::new()),
            db: Mutex::new(db),
            apps: Mutex::new(AppsState::default()),
            growth: Mutex::new(None),
        }
    }
}
