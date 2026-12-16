use std::sync::Arc;

use tauri::State;

use crate::error::AppError;
use crate::models::{ItemsFilter, ItemsPage, RuleGroup, Safety, ScanSummary, TreeNodeDto};
use crate::scanner::tree::ScanResult;
use crate::state::AppState;

fn get_scan_arc(state: &AppState, scan_id: &str) -> Result<Arc<ScanResult>, AppError> {
    let guard = state
        .scans
        .lock()
        .map_err(|e| AppError::Internal(format!("Scan lock poisoned: {e}")))?;
    guard
        .get(scan_id)
        .cloned()
        .ok_or_else(|| AppError::ScanNotFound(scan_id.to_string()))
}

#[tauri::command]
pub fn get_summary(state: State<'_, AppState>, scan_id: String) -> Result<ScanSummary, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    Ok(scan.summary.clone())
}

#[tauri::command]
pub fn get_tree_children(
    state: State<'_, AppState>,
    scan_id: String,
    node_id: Option<u64>,
) -> Result<Vec<TreeNodeDto>, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    Ok(scan.get_tree_children(node_id))
}

#[tauri::command]
pub fn get_items(
    state: State<'_, AppState>,
    scan_id: String,
    filter: ItemsFilter,
    sort: Option<String>,
    page: u64,
    page_size: u64,
) -> Result<ItemsPage, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    Ok(scan.query_items(&filter, sort.as_deref(), page, page_size))
}

#[tauri::command]
pub fn get_rule_groups(
    state: State<'_, AppState>,
    scan_id: String,
    safety: Option<Safety>,
) -> Result<Vec<RuleGroup>, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    Ok(scan.get_rule_groups(safety))
}
