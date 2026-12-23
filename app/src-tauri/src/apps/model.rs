//! Data types for the "Apps" feature (installed apps, uninstall, leftovers).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::Safety;
use crate::platform::registry::Hive;

/// What sort of software an installed entry is. Drives the safety level and the explanation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum AppKind {
    /// A normal program the user installed.
    App,
    /// A programming tool other projects may depend on (Node.js, Python, Git…).
    DevTool,
    /// A shared runtime other apps need (Visual C++, .NET, WebView2…).
    Runtime,
    /// Hardware driver / vendor control software.
    Driver,
}

/// Why an app cannot be uninstalled from SpaceWise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum AppLockReason {
    /// This is SpaceWise itself.
    SelfApp,
    /// Windows marks it as "cannot be removed".
    NoRemove,
    /// It has no registered uninstaller.
    NoUninstaller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum SizeSource {
    /// We added up the files in its folder.
    Measured,
    /// The size the app's installer reported to Windows.
    Estimated,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum UninstallMethod {
    /// Windows Installer package (`msiexec /x`).
    Msi,
    /// The app's own uninstaller program.
    Program,
    /// Sandbox demo app (simulated, test builds only).
    Demo,
    /// Microsoft Store app: Windows Settings removes it.
    Store,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum InstallDateSource {
    /// Reported directly by the app's installer in the registry.
    Registry,
    /// When the app's install folder was created on disk.
    FolderCreated,
    /// When Windows last updated the app's uninstall registry entry.
    RegistryModified,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum SignatureStatus {
    Verified,
    Unsigned,
    Invalid,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum StartupLocation {
    CurrentUserRun,
    AllUsersRun,
    StartupFolder,
    /// Startup task of a Microsoft Store app.
    StoreTask,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppStartupItem {
    pub name: String,
    pub location: StartupLocation,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum ServiceStartType {
    Auto,
    Manual,
    Disabled,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppServiceItem {
    pub name: String,
    pub display_name: String,
    pub start_type: ServiceStartType,
    pub is_driver: bool,
    pub runs_as_system: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum PrivacyCapability {
    Camera,
    Microphone,
    Location,
    Contacts,
    ScreenCapture,
    Passkeys,
    Files,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppPrivacyAccess {
    pub capability: PrivacyCapability,
    #[ts(type = "number | null")]
    pub last_used_ms: Option<i64>,
    pub in_use_now: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppFirewallAccess {
    pub inbound_allow_count: u32,
    pub outbound_allow_count: u32,
}

/// Deep, read-only background activity, permissions, and trust details for one installed app.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppDetails {
    pub id: String,
    pub running: bool,
    pub running_processes: Vec<String>,
    pub startup_items: Vec<AppStartupItem>,
    pub services: Vec<AppServiceItem>,
    pub privacy_access: Vec<AppPrivacyAccess>,
    pub firewall: AppFirewallAccess,
    pub signature_status: SignatureStatus,
    pub signature_signer: Option<String>,
    /// The program file whose signature was checked.
    pub main_exe: Option<String>,
    /// False when Windows doesn't record where the app lives, so "nothing found" below would
    /// only mean "we can't tell".
    pub can_inspect: bool,
    pub has_system_scope: bool,
    pub has_admin_service: bool,
}

/// One installed app, as shown in the Apps list.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: Option<String>,
    pub version: Option<String>,
    #[ts(type = "number | null")]
    pub install_date_ms: Option<i64>,
    pub install_date_source: InstallDateSource,
    /// When the installed version arrived, if that is later than the first install.
    #[ts(type = "number | null")]
    pub updated_ms: Option<i64>,
    pub install_dir: Option<String>,
    #[ts(type = "number")]
    pub size_bytes: u64,
    pub size_source: SizeSource,
    /// Last time Windows recorded the app being started (ms since epoch), if known.
    #[ts(type = "number | null")]
    pub last_used_ms: Option<i64>,
    pub running: bool,
    pub running_processes: Vec<String>,
    pub kind: AppKind,
    pub safety: Safety,
    pub lock_reason: Option<AppLockReason>,
    pub per_user: bool,
    pub method: UninstallMethod,
    pub is_demo: bool,
}

/// Result of the slower second pass (folder sizes + extra usage data).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppMeasurement {
    pub id: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    pub size_source: SizeSource,
    #[ts(type = "number | null")]
    pub last_used_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum LeftoverKind {
    InstallFolder,
    AppData,
    LocalAppData,
    LocalLow,
    ProgramData,
    ProgramFiles,
    StartMenu,
    Desktop,
    Documents,
    ProfileFolder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum LeftoverConfidence {
    High,
    Medium,
    Low,
}

/// A file or folder an uninstalled app left behind.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppLeftover {
    pub id: u32,
    pub path: String,
    pub name: String,
    pub kind: LeftoverKind,
    pub is_dir: bool,
    #[ts(type = "number")]
    pub size_bytes: u64,
    pub confidence: LeftoverConfidence,
    pub safety: Safety,
    /// Plain-English reason when `safety` is Locked (SpaceWise will not delete it).
    pub lock_reason: Option<String>,
    /// A running program is using files inside it.
    pub in_use: bool,
    /// Lives in an all-users folder (Program Files / ProgramData / all-users Start Menu): allowed
    /// only as Not recommended, and Windows may need SpaceWise to run as administrator.
    pub all_users: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct LeftoverOutcome {
    pub id: u32,
    pub path: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// "cleaned" or "skipped".
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct LeftoverCleanResult {
    #[ts(type = "number")]
    pub cleaned_count: u64,
    #[ts(type = "number")]
    pub skipped_count: u64,
    #[ts(type = "number")]
    pub freed_bytes: u64,
    pub outcomes: Vec<LeftoverOutcome>,
}

/// Where an app record came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppSource {
    Registry { hive: Hive, key_name: String },
    /// Microsoft Store package, by package family name.
    Store { family: String },
    Demo,
}

/// Internal, full description of an installed app (never sent to the UI as-is).
#[derive(Debug, Clone)]
pub struct AppRecord {
    pub id: String,
    pub source: AppSource,
    pub name: String,
    pub publisher: Option<String>,
    pub version: Option<String>,
    pub install_date_ms: Option<i64>,
    pub install_date_source: InstallDateSource,
    pub updated_ms: Option<i64>,
    /// Validated install folder (never a drive root, Windows folder or shared parent folder).
    pub install_dir: Option<PathBuf>,
    /// Raw registry `DisplayIcon` value (icon file + index), if any.
    pub display_icon: Option<String>,
    pub estimated_bytes: Option<u64>,
    pub uninstall_cmd: Option<String>,
    pub msi_product_code: Option<String>,
    pub kind: AppKind,
    pub safety: Safety,
    pub lock_reason: Option<AppLockReason>,
    pub method: UninstallMethod,
}

impl AppRecord {
    pub fn is_demo(&self) -> bool {
        self.source == AppSource::Demo
    }

    pub fn per_user(&self) -> bool {
        matches!(
            self.source,
            AppSource::Store { .. }
                | AppSource::Registry {
                    hive: Hive::CurrentUser,
                    ..
                }
        )
    }

    pub fn store_family(&self) -> Option<&str> {
        match &self.source {
            AppSource::Store { family } => Some(family),
            _ => None,
        }
    }
}

/// A leftover the backend found, with the absolute path kept server-side.
#[derive(Debug, Clone)]
pub struct LeftoverRecord {
    pub dto: AppLeftover,
    pub path: PathBuf,
}
