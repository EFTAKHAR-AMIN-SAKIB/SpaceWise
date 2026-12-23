//! Microsoft Store (MSIX) apps of the current user — read-only and offline.
//!
//! SpaceWise lists them, but Windows itself removes them: the UI opens Windows Settings.

use std::path::{Path, PathBuf};

use windows::core::HSTRING;
use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::PackageManager;

use crate::apps::classify::{app_safety, classify_kind};
use crate::apps::inventory::{folder_created_ms, pick_install_dates};
use crate::apps::model::{AppRecord, AppSource, UninstallMethod};
use crate::apps::png::base64;
use crate::platform::registry::{filetime_to_unix_ms, Hive, RegKey};
use crate::rules::paths::PathResolver;

/// Logos bigger than this are not worth sending to the UI.
const MAX_LOGO_BYTES: u64 = 512 * 1024;

const WINDOWS_CORE: &[&str] = &[
    "microsoft.windowsstore_",
    "microsoft.storepurchaseapp_",
    "microsoft.desktopappinstaller_",
    "microsoft.sechealthui_",
];

/// Usage-index key for a Store app ("Family!App" launches in Windows' own history).
pub fn usage_token(family: &str) -> String {
    format!("store:{}", family.to_lowercase())
}

/// All Store apps the current user can remove. Empty when Windows refuses the query.
pub fn read_store_apps(resolver: &PathResolver) -> Vec<AppRecord> {
    let Ok(packages) = PackageManager::new()
        .and_then(|pm| pm.FindPackagesByUserSecurityId(&HSTRING::new()))
    else {
        return Vec::new();
    };
    let mut out: Vec<AppRecord> = packages
        .into_iter()
        .filter_map(|p| record_from_package(&p, resolver))
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

fn record_from_package(p: &Package, resolver: &PathResolver) -> Option<AppRecord> {
    // Shared frameworks, language packs, and parts of Windows are not "apps you installed".
    if p.IsFramework().unwrap_or(true)
        || p.IsResourcePackage().unwrap_or(true)
        || p.SignatureKind().ok()? != PackageSignatureKind::Store
    {
        return None;
    }
    let id = p.Id().ok()?;
    let family = id.FamilyName().ok()?.to_string();
    // Core parts of Windows that must stay, and add-ons without a Start menu entry (codecs,
    // runtimes, language packs): not apps the user would look for here.
    if WINDOWS_CORE.iter().any(|c| family.to_lowercase().starts_with(c))
        || p.GetAppListEntries().and_then(|l| l.Size()).unwrap_or(0) == 0
    {
        return None;
    }
    let name = p.DisplayName().ok()?.to_string().trim().to_string();
    if family.is_empty() || name.is_empty() || name.starts_with("ms-resource:") {
        return None;
    }
    let publisher = p
        .PublisherDisplayName()
        .ok()
        .map(|s| s.to_string().trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("ms-resource:"));
    let version = id
        .Version()
        .ok()
        .map(|v| format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision));
    let install_dir = p
        .InstalledPath()
        .ok()
        .map(|s| PathBuf::from(s.to_string()))
        .filter(|d| d.is_absolute());

    // Windows' "installed date" of a package is when THIS VERSION arrived. The app's data folder
    // is created once, when the user first gets the app.
    let version_ms = p
        .InstalledDate()
        .ok()
        .and_then(|d| u64::try_from(d.UniversalTime).ok())
        .and_then(filetime_to_unix_ms);
    let data_dir = Path::new(&resolver.local_appdata).join("Packages").join(&family);
    let dates = pick_install_dates(version_ms, folder_created_ms(&data_dir), None);

    let logo = p
        .Logo()
        .and_then(|u| u.RawUri())
        .ok()
        .and_then(|u| logo_file(&u.to_string()))
        .map(|f| f.to_string_lossy().to_string());
    let kind = classify_kind(&name, publisher.as_deref());

    Some(AppRecord {
        id: format!("store:{family}"),
        source: AppSource::Store { family },
        name,
        publisher,
        version,
        install_date_ms: dates.installed_ms,
        install_date_source: dates.source,
        updated_ms: dates.updated_ms,
        install_dir,
        display_icon: logo,
        estimated_bytes: None,
        uninstall_cmd: None,
        msi_product_code: None,
        kind,
        safety: app_safety(kind, None),
        lock_reason: None,
        method: UninstallMethod::Store,
    })
}

/// `file:///C:/…/Logo.png` or a plain path → an existing PNG (trying Windows' scale variants).
fn logo_file(raw: &str) -> Option<PathBuf> {
    let plain = raw.strip_prefix("file:///").unwrap_or(raw).replace("%20", " ");
    let path = PathBuf::from(plain.replace('/', r"\"));
    if !path.is_absolute() {
        return None;
    }
    if path.is_file() {
        return Some(path);
    }
    let stem = path.file_stem()?.to_string_lossy().to_string();
    ["scale-200", "scale-100", "scale-150", "scale-125", "scale-400"]
        .iter()
        .map(|s| path.with_file_name(format!("{stem}.{s}.png")))
        .find(|p| p.is_file())
}

/// The Store app's logo as a data URL.
pub fn logo_data_url(path: &Path) -> Option<String> {
    let is_png = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if !is_png || std::fs::metadata(path).ok()?.len() > MAX_LOGO_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(format!("data:image/png;base64,{}", base64(&bytes)))
}

/// Start-with-Windows tasks of a Store app as `(task name, enabled)`.
pub fn startup_tasks(family: &str) -> Vec<(String, bool)> {
    let root = format!(
        r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\{family}"
    );
    let Some(key) = RegKey::open(Hive::CurrentUser, &root) else {
        return Vec::new();
    };
    key.subkey_names()
        .into_iter()
        .filter_map(|name| {
            let state = key.open_sub(&name)?.get_dword("State")?;
            // StartupTaskState: 2 = Enabled, 4 = EnabledByPolicy.
            Some((name, state == 2 || state == 4))
        })
        .collect()
}

/// Opens Windows Settings → Apps, where Windows removes Store apps.
pub fn open_windows_apps_settings() -> std::io::Result<()> {
    std::process::Command::new("explorer.exe")
        .arg("ms-settings:appsfeatures")
        .spawn()
        .map(|_| ())
}
