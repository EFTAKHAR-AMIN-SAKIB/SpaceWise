use std::path::Path;
use std::sync::atomic::Ordering;

use rayon::prelude::*;
use tauri::State;

use crate::commands::{get_scan_arc, run_blocking};
use crate::error::AppError;
use crate::models::{GitState, Project};
use crate::projects::git::inspect_git_state;
use crate::state::AppState;

#[tauri::command]
pub async fn get_projects(
    state: State<'_, AppState>,
    scan_id: String,
) -> Result<Vec<Project>, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;

    run_blocking(move || {
        if !scan.git_checked.load(Ordering::Relaxed) {
            // Copy the roots out so the projects mutex is NOT held while git runs.
            let roots: Vec<(u64, String)> = {
                let projects = scan
                    .projects
                    .lock()
                    .map_err(|e| AppError::Internal(format!("Projects lock poisoned: {e}")))?;
                projects.iter().map(|p| (p.id, p.root.clone())).collect()
            };

            let git_states: Vec<(u64, GitState)> = roots
                .par_iter()
                .map(|(id, root)| (*id, inspect_git_state(Path::new(root))))
                .collect();

            let mut projects = scan
                .projects
                .lock()
                .map_err(|e| AppError::Internal(format!("Projects lock poisoned: {e}")))?;
            for (id, gs) in git_states {
                if let Some(proj) = projects.iter_mut().find(|p| p.id == id) {
                    proj.git = gs;
                }
            }
            scan.git_checked.store(true, Ordering::Relaxed);
        }

        let projects = scan
            .projects
            .lock()
            .map_err(|e| AppError::Internal(format!("Projects lock poisoned: {e}")))?;
        Ok(projects.clone())
    })
    .await
}
