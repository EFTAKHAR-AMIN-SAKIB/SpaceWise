use tauri::State;

use crate::commands::{get_scan_arc, run_blocking};
use crate::error::AppError;
use crate::models::{ItemsFilter, ItemsPage, RuleGroup, Safety, ScanSummary, TreeNodeDto};
use crate::state::AppState;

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
pub async fn get_items(
    state: State<'_, AppState>,
    scan_id: String,
    filter: ItemsFilter,
    sort: Option<String>,
    page: u64,
    page_size: u64,
) -> Result<ItemsPage, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    run_blocking(move || Ok(scan.query_items(&filter, sort.as_deref(), page, page_size))).await
}

#[tauri::command]
pub async fn get_rule_groups(
    state: State<'_, AppState>,
    scan_id: String,
    safety: Option<Safety>,
) -> Result<Vec<RuleGroup>, AppError> {
    let scan = get_scan_arc(&state, &scan_id)?;
    run_blocking(move || Ok(scan.get_rule_groups(safety))).await
}
