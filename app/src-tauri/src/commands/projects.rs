use std::path::Path;
use std::sync::atomic::Ordering;

use rayon::prelude::*;
use tauri::State;

use crate::error::AppError;
use crate::models::{GitState, Project};
use crate::projects::git::inspect_git_state;
use crate::state::AppState;

#[tauri::command]
pub fn get_projects(state: State<'_, AppState>, scan_id: String) -> Result<Vec<Project>, AppError> {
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

    if !scan.git_checked.load(Ordering::Relaxed) {
        let mut projects_guard = scan
            .projects
            .lock()
            .map_err(|e| AppError::Internal(format!("Projects lock poisoned: {e}")))?;

        let git_states: Vec<GitState> = projects_guard
            .par_iter()
            .map(|p| inspect_git_state(Path::new(&p.root)))
            .collect();

        for (proj, gs) in projects_guard.iter_mut().zip(git_states) {
            proj.git = gs;
        }
        scan.git_checked.store(true, Ordering::Relaxed);
    }

    let projects_guard = scan
        .projects
        .lock()
        .map_err(|e| AppError::Internal(format!("Projects lock poisoned: {e}")))?;
    Ok(projects_guard.clone())
}
