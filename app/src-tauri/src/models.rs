use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum Safety {
    Safe,
    Rebuildable,
    Review,
    NotRecommended,
    Locked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum Category {
    SystemJunk,
    BrowserCache,
    AppCache,
    AiTools,
    DevCache,
    DevArtifacts,
    Screenshots,
    Downloads,
    Videos,
    Photos,
    Audio,
    Documents,
    Archives,
    Installers,
    DiskImages,
    VirtualDisks,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum ScanMode {
    Quick,
    Full,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct DriveInfo {
    pub letter: String,
    pub label: String,
    pub kind: String,
    pub fs: String,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub free: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ScanProgress {
    pub scan_id: String,
    #[ts(type = "number")]
    pub files: u64,
    #[ts(type = "number")]
    pub dirs: u64,
    #[ts(type = "number")]
    pub bytes: u64,
    pub current_path: String,
    #[ts(type = "number")]
    pub errors: u64,
    #[ts(type = "number")]
    pub elapsed_ms: u64,
    pub phase: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ItemFlags {
    pub cloud_synced: bool,
    pub cloud_placeholder: bool,
    pub requires_admin: bool,
    pub app_running: Option<String>,
    #[ts(type = "number | null")]
    pub in_project: Option<u64>,
    pub locked: bool,
    pub reparse_point: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct Item {
    #[ts(type = "number")]
    pub id: u64,
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    #[ts(type = "number")]
    pub size: u64,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    #[ts(type = "number")]
    pub file_count: u64,
    #[ts(type = "number")]
    pub modified: i64,
    #[ts(type = "number")]
    pub accessed: i64,
    pub safety: Safety,
    pub category: Category,
    pub rule_id: Option<String>,
    pub flags: ItemFlags,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct CategoryBreakdown {
    pub category: Category,
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    pub count: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct SafetyBreakdown {
    #[ts(type = "number")]
    pub safe: u64,
    #[ts(type = "number")]
    pub rebuildable: u64,
    #[ts(type = "number")]
    pub review: u64,
    #[ts(type = "number")]
    pub not_recommended: u64,
    #[ts(type = "number")]
    pub locked: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct BigFolderEntry {
    #[ts(type = "number")]
    pub node_id: u64,
    pub name: String,
    pub path: String,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    #[ts(type = "number")]
    pub file_count: u64,
    pub safety: Safety,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ScanSummary {
    pub scan_id: String,
    pub roots: Vec<String>,
    pub mode: ScanMode,
    #[ts(type = "number")]
    pub total_files: u64,
    #[ts(type = "number")]
    pub total_dirs: u64,
    #[ts(type = "number")]
    pub total_bytes: u64,
    #[ts(type = "number")]
    pub total_on_disk: u64,
    #[ts(type = "number")]
    pub access_denied_count: u64,
    #[ts(type = "number")]
    pub elapsed_ms: u64,
    #[ts(type = "number")]
    pub finished_at: i64,
    #[ts(type = "number")]
    pub reclaimable_bytes: u64,
    pub by_safety: SafetyBreakdown,
    pub by_category: Vec<CategoryBreakdown>,
    pub top_folders: Vec<BigFolderEntry>,
    #[ts(type = "number")]
    pub large_files_count: u64,
    #[ts(type = "number")]
    pub large_files_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct TreeNodeDto {
    #[ts(type = "number")]
    pub id: u64,
    #[ts(type = "number | null")]
    pub parent_id: Option<u64>,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    #[ts(type = "number")]
    pub size: u64,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    #[ts(type = "number")]
    pub file_count: u64,
    #[ts(type = "number")]
    pub modified: i64,
    pub safety: Safety,
    pub category: Category,
    pub has_children: bool,
    pub flags: ItemFlags,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ItemsFilter {
    pub rule_id: Option<String>,
    pub category: Option<Category>,
    pub safety: Option<Safety>,
    #[ts(type = "number | null")]
    pub min_size: Option<u64>,
    #[ts(type = "number | null")]
    pub older_than_days: Option<u64>,
    pub path_prefix: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ItemsPage {
    pub items: Vec<Item>,
    #[ts(type = "number")]
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct RuleGroup {
    pub rule_id: String,
    pub title: String,
    pub safety: Safety,
    pub category: Category,
    #[ts(type = "number")]
    pub item_count: u64,
    #[ts(type = "number")]
    pub total_on_disk: u64,
    pub why: String,
    pub impact: String,
    pub undo: String,
    pub close_apps: Vec<String>,
    pub command: Option<String>,
    pub action: String,
    pub requires_admin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum GitState {
    Synced,
    Uncommitted,
    Unpushed,
    NoRemote,
    NotGit,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ProjectArtifact {
    #[ts(type = "number")]
    pub item_id: u64,
    pub folder_name: String,
    pub path: String,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    #[ts(type = "number")]
    pub modified: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct Project {
    #[ts(type = "number")]
    pub id: u64,
    pub root: String,
    pub name: String,
    pub stacks: Vec<String>,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub rebuildable: u64,
    #[ts(type = "number")]
    pub last_activity: i64,
    pub git: GitState,
    #[ts(type = "Array<number>")]
    pub artifact_item_ids: Vec<u64>,
    pub artifacts: Vec<ProjectArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AiToolBucket {
    #[ts(type = "number")]
    pub item_id: u64,
    pub label: String,
    pub safety: Safety,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    pub note: Option<String>,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AiToolSummary {
    pub id: String,
    pub name: String,
    pub initial: String,
    pub accent_color: String,
    pub running: bool,
    pub process_name: Option<String>,
    pub subtitle: Option<String>,
    #[ts(type = "number")]
    pub total: u64,
    pub command_tip: Option<String>,
    pub buckets: Vec<AiToolBucket>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum CleanMode {
    Recycle,
    PermanentSafeOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct PreflightItem {
    #[ts(type = "number")]
    pub item_id: u64,
    pub name: String,
    pub path: String,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    pub safety: Safety,
    pub rule_id: Option<String>,
    pub is_override: bool,
    pub impact: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct BlockedItem {
    #[ts(type = "number")]
    pub item_id: u64,
    pub name: String,
    pub path: String,
    pub safety: Safety,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct CleanWarning {
    pub kind: String,
    pub message: String,
    #[ts(type = "Array<number>")]
    pub item_ids: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct PreflightReport {
    pub plan_id: String,
    pub ok: Vec<PreflightItem>,
    pub overrides: Vec<PreflightItem>,
    pub blocked: Vec<BlockedItem>,
    pub warnings: Vec<CleanWarning>,
    #[ts(type = "number")]
    pub total_bytes: u64,
    pub sandbox_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct CleanProgress {
    pub plan_id: String,
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub total: u64,
    pub current_path: String,
    #[ts(type = "number")]
    pub freed_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct CleanItemOutcome {
    #[ts(type = "number")]
    pub item_id: u64,
    pub path: String,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    pub safety: Safety,
    pub method: String,
    pub status: String,
    pub reason: Option<String>,
    pub rule_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct CleanResult {
    pub run_id: String,
    pub method: CleanMode,
    #[ts(type = "number")]
    pub cleaned_count: u64,
    #[ts(type = "number")]
    pub skipped_count: u64,
    #[ts(type = "number")]
    pub freed_bytes: u64,
    #[ts(type = "number")]
    pub recycled_bytes: u64,
    #[ts(type = "number")]
    pub permanent_bytes: u64,
    pub outcomes: Vec<CleanItemOutcome>,
}

/// One folder that got bigger since an earlier scan.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct GrowthEntry {
    pub name: String,
    pub path: String,
    #[ts(type = "number")]
    pub grew_bytes: u64,
    #[ts(type = "number")]
    pub size_on_disk: u64,
}

/// "What grew?": this scan compared with an earlier one of the same drives.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ScanGrowth {
    #[ts(type = "number")]
    pub since_ts: i64,
    #[ts(type = "number")]
    pub total_before: u64,
    #[ts(type = "number")]
    pub total_now: u64,
    pub folders: Vec<GrowthEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct HistoryItemDto {
    #[ts(type = "number")]
    pub id: i64,
    pub path: String,
    #[ts(type = "number")]
    pub size_on_disk: u64,
    pub rule_id: Option<String>,
    pub safety: Safety,
    pub method: String,
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct HistoryRunDto {
    pub run_id: String,
    #[ts(type = "number")]
    pub ts: i64,
    #[ts(type = "number")]
    pub item_count: u64,
    #[ts(type = "number")]
    pub total_bytes: u64,
    pub method: String,
    pub items: Vec<HistoryItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct RecycleBinInfo {
    #[ts(type = "number")]
    pub size_bytes: u64,
    #[ts(type = "number")]
    pub item_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct CommandRunResult {
    pub command: String,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct DuplicateCopyDto {
    #[ts(type = "number")]
    pub item_id: u64,
    pub name: String,
    pub path: String,
    #[ts(type = "number")]
    pub modified: i64,
    pub safety: Safety,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct DuplicateGroupDto {
    pub hash: String,
    #[ts(type = "number")]
    pub size_each: u64,
    #[ts(type = "number")]
    pub wasted_bytes: u64,
    pub copies: Vec<DuplicateCopyDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct DuplicateProgress {
    pub scan_id: String,
    pub stage: String,
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
#[serde(default)]
pub struct AppSettings {
    pub language: String,
    pub theme: String,
    #[ts(type = "number")]
    pub large_file_min_mb: u64,
    #[ts(type = "number")]
    pub old_file_days: u64,
    pub permanent_delete_safe: bool,
    pub excluded_folders: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            theme: "dark".to_string(),
            large_file_min_mb: 500,
            old_file_days: 365,
            permanent_delete_safe: false,
            excluded_folders: Vec::new(),
        }
    }
}

#[cfg(test)]
mod settings_tests {
    use super::AppSettings;

    #[test]
    fn test_settings_missing_fields_fall_back_to_defaults() {
        let parsed: AppSettings =
            serde_json::from_str(r#"{"language":"bn","excluded_folders":["D:\\Keep"]}"#)
                .expect("partial settings parse");
        assert_eq!(parsed.language, "bn");
        assert_eq!(parsed.excluded_folders, vec![r"D:\Keep".to_string()]);
        assert_eq!(parsed.theme, "dark");
        assert_eq!(parsed.large_file_min_mb, 500);
        assert!(!parsed.permanent_delete_safe);
    }
}
