//! Reads the list of installed desktop apps from the Windows "Uninstall" registry keys
//! (the same list "Settings → Apps" shows). Read-only.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::apps::classify::{app_safety, classify_kind};
use crate::apps::model::{
    AppLockReason, AppRecord, AppSource, InstallDateSource, UninstallMethod,
};
use crate::apps::uninstall::{msi_product_code_from, parse_command_line};
use crate::platform::registry::{Hive, RegKey};
use crate::rules::paths::{normalize_path, PathResolver};

pub const UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const HIVES: [Hive; 3] = [
    Hive::LocalMachine64,
    Hive::LocalMachine32,
    Hive::CurrentUser,
];

/// Lists every installed app that has a name and is not a hidden system component or update.
pub fn read_installed_apps(resolver: &PathResolver) -> Vec<AppRecord> {
    let mut out: Vec<AppRecord> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();

    for hive in HIVES {
        let Some(root) = RegKey::open(hive, UNINSTALL_KEY) else {
            continue;
        };
        for key_name in root.subkey_names() {
            let Some(key) = root.open_sub(&key_name) else {
                continue;
            };
            let Some(rec) = record_from_key(&key, hive, &key_name, resolver) else {
                continue;
            };
            // The same product can be registered in more than one view; show it once.
            let dedupe = (
                rec.name.to_lowercase(),
                rec.version.clone().unwrap_or_default().to_lowercase(),
            );
            if seen.insert(dedupe) {
                out.push(rec);
            }
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// Re-reads one registry entry (used right before uninstalling and to check it is gone).
pub fn read_one(hive: Hive, key_name: &str, resolver: &PathResolver) -> Option<AppRecord> {
    let root = RegKey::open(hive, UNINSTALL_KEY)?;
    let key = root.open_sub(key_name)?;
    record_from_key(&key, hive, key_name, resolver)
}

/// True while the uninstall entry still exists (any values) in the registry.
pub fn entry_exists(hive: Hive, key_name: &str) -> bool {
    RegKey::open(hive, UNINSTALL_KEY)
        .and_then(|root| root.open_sub(key_name))
        .is_some_and(|k| k.get_string("DisplayName").is_some())
}

fn record_from_key(
    key: &RegKey,
    hive: Hive,
    key_name: &str,
    resolver: &PathResolver,
) -> Option<AppRecord> {
    let name = key.get_string("DisplayName")?;
    if key.get_dword("SystemComponent") == Some(1) || key.get_string("ParentKeyName").is_some() {
        return None;
    }
    if let Some(rt) = key.get_string("ReleaseType") {
        let rt = rt.to_lowercase();
        if rt.contains("update") || rt.contains("hotfix") {
            return None;
        }
    }
    if is_kb_update(&name) {
        return None;
    }

    let publisher = key.get_string("Publisher");
    let version = key.get_string("DisplayVersion");
    let estimated_bytes = key
        .get_dword("EstimatedSize")
        .filter(|kb| *kb > 0)
        .map(|kb| u64::from(kb) * 1024);
    let uninstall_cmd = key.get_string("UninstallString");
    let display_icon = key.get_string("DisplayIcon");
    let is_msi = key.get_dword("WindowsInstaller") == Some(1);
    let no_remove = key.get_dword("NoRemove") == Some(1);

    let install_dir = key
        .get_string("InstallLocation")
        .map(|s| PathBuf::from(s.trim_matches('"')))
        .filter(|p| is_reasonable_install_dir(p, resolver))
        .or_else(|| {
            display_icon
                .as_deref()
                .and_then(exe_from_icon)
                .and_then(|exe| exe.parent().map(Path::to_path_buf))
                .filter(|p| is_reasonable_install_dir(p, resolver))
        })
        .or_else(|| {
            uninstall_cmd
                .as_deref()
                .and_then(parse_command_line)
                .filter(|(exe, args)| uninstaller_lives_in_app_dir(exe, args))
                .and_then(|(exe, _)| exe.parent().map(Path::to_path_buf))
                .filter(|p| is_reasonable_install_dir(p, resolver))
        });

    let dates = pick_install_dates(
        key.get_string("InstallDate").and_then(|d| parse_install_date(&d)),
        install_dir.as_deref().and_then(folder_created_ms),
        key.last_write_time_ms(),
    );

    let msi_product_code = if is_msi {
        msi_product_code_from(key_name)
            .or_else(|| uninstall_cmd.as_deref().and_then(msi_product_code_from))
    } else {
        uninstall_cmd
            .as_deref()
            .filter(|c| c.to_lowercase().contains("msiexec"))
            .and_then(msi_product_code_from)
    };

    let method = if msi_product_code.is_some() {
        UninstallMethod::Msi
    } else if uninstall_cmd
        .as_deref()
        .and_then(parse_command_line)
        .is_some()
    {
        UninstallMethod::Program
    } else {
        UninstallMethod::None
    };

    let is_self = name.trim().eq_ignore_ascii_case("spacewise")
        || install_dir
            .as_ref()
            .zip(resolver.self_install_dir.as_ref())
            .is_some_and(|(d, own)| &normalize_path(d) == own);

    let lock_reason = if is_self {
        Some(AppLockReason::SelfApp)
    } else if no_remove {
        Some(AppLockReason::NoRemove)
    } else if method == UninstallMethod::None {
        Some(AppLockReason::NoUninstaller)
    } else {
        None
    };

    let kind = classify_kind(&name, publisher.as_deref());
    let safety = app_safety(kind, lock_reason);

    Some(AppRecord {
        id: format!("{}:{}", hive.short(), key_name),
        source: AppSource::Registry {
            hive,
            key_name: key_name.to_string(),
        },
        name,
        publisher,
        version,
        install_date_ms: dates.installed_ms,
        install_date_source: dates.source,
        updated_ms: dates.updated_ms,
        install_dir,
        display_icon,
        estimated_bytes,
        uninstall_cmd,
        msi_product_code,
        kind,
        safety,
        lock_reason,
        method,
    })
}

/// Only a dedicated uninstaller (unins000.exe, uninstall.exe, Squirrel `Update.exe --uninstall`)
/// reliably sits in the app's own folder. Shared launchers (steam.exe…) do not.
fn uninstaller_lives_in_app_dir(exe: &Path, args: &str) -> bool {
    let name = exe
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    name.contains("unins")
        || name.contains("uninst")
        || name.contains("remove")
        || (name == "update.exe" && args.to_lowercase().contains("--uninstall"))
}

fn is_kb_update(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    let starts_kb =
        |s: &str| s.starts_with("kb") && s[2..].chars().next().is_some_and(|c| c.is_ascii_digit());
    starts_kb(&lower)
        || lower
            .match_indices("(kb")
            .any(|(i, _)| starts_kb(&lower[i + 1..]))
}

/// "C:\Program Files\App\app.exe,0" → "C:\Program Files\App\app.exe" (only .exe files).
fn exe_from_icon(icon: &str) -> Option<PathBuf> {
    let s = icon.trim().trim_matches('"');
    let lower = s.to_lowercase();
    let idx = lower.find(".exe")?;
    let p = PathBuf::from(s[..idx + 4].trim_matches('"'));
    p.is_absolute().then_some(p)
}

/// When an app was first installed, how we know, and when it was last updated (if later).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallDates {
    pub installed_ms: Option<i64>,
    pub source: InstallDateSource,
    pub updated_ms: Option<i64>,
}

/// The installer's own date is rewritten by every update (Chrome, Edge, Telegram… report their
/// last update there). When the app's folder is clearly older, the folder shows the first
/// install and the installer's date is the last update.
pub fn pick_install_dates(
    reported: Option<i64>,
    folder_created: Option<i64>,
    key_written: Option<i64>,
) -> InstallDates {
    // `InstallDate` is a calendar day without a time zone: ignore differences up to two days.
    const SAME_INSTALL_MS: i64 = 2 * 86_400_000;
    let (installed_ms, source, updated_ms) = match (reported, folder_created) {
        (Some(r), Some(f)) if r - f > SAME_INSTALL_MS => {
            (Some(f), InstallDateSource::FolderCreated, Some(r))
        }
        (Some(r), _) => (Some(r), InstallDateSource::Registry, None),
        (None, Some(f)) => (Some(f), InstallDateSource::FolderCreated, None),
        (None, None) => match key_written {
            Some(k) => (Some(k), InstallDateSource::RegistryModified, None),
            None => (None, InstallDateSource::Unknown, None),
        },
    };
    InstallDates {
        installed_ms,
        source,
        updated_ms,
    }
}

/// Folder creation timestamp in Unix milliseconds, sanity-checked to `[2000-01-01, now + 1 day]`.
pub fn folder_created_ms(dir: &Path) -> Option<i64> {
    let created = std::fs::metadata(dir).ok()?.created().ok()?;
    let ms = i64::try_from(created.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis()).ok()?;
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(ms);
    (946_684_800_000..=now_ms.saturating_add(86_400_000))
        .contains(&ms)
        .then_some(ms)
}

/// `"20240315"`, `"2024-03-15"`, or `"2024/03/15"` → milliseconds since 1970 (UTC midnight).
pub fn parse_install_date(s: &str) -> Option<i64> {
    let s = s.trim();
    let (y, m, d): (i64, i64, i64) = if s.len() == 8 && s.chars().all(|c| c.is_ascii_digit()) {
        (s[0..4].parse().ok()?, s[4..6].parse().ok()?, s[6..8].parse().ok()?)
    } else if s.len() == 10 {
        let bytes = s.as_bytes();
        let sep = bytes[4];
        if (sep == b'-' || sep == b'/') && bytes[7] == sep {
            let ys = &s[0..4];
            let ms = &s[5..7];
            let ds = &s[8..10];
            if !ys.chars().all(|c| c.is_ascii_digit())
                || !ms.chars().all(|c| c.is_ascii_digit())
                || !ds.chars().all(|c| c.is_ascii_digit())
            {
                return None;
            }
            (ys.parse().ok()?, ms.parse().ok()?, ds.parse().ok()?)
        } else {
            return None;
        }
    } else {
        return None;
    };
    if !(1990..=2200).contains(&y) || !(1..=12).contains(&m) || d < 1 {
        return None;
    }
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    if d > days_from_civil(ny, nm, 1) - days_from_civil(y, m, 1) {
        return None; // e.g. 31 February
    }
    Some(days_from_civil(y, m, d) * 86_400_000)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// An install folder must be a real, app-specific folder. Shared parents (Program Files itself,
/// AppData, the Windows folder, installer caches, drive roots…) are rejected so we never measure,
/// open or match them as "this app's folder".
pub fn is_reasonable_install_dir(path: &Path, resolver: &PathResolver) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let norm = normalize_path(path);
    let b = norm.as_bytes();
    if b.len() < 4 || !(b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
        return false;
    }
    let inside =
        |root: &str| !root.is_empty() && (norm == root || norm.starts_with(&format!(r"{root}\")));
    let local_programs = format!(r"{}\programs", resolver.local_appdata);
    let shared_exact = [
        resolver.program_files.as_str(),
        resolver.program_files_x86.as_str(),
        resolver.program_data.as_str(),
        resolver.appdata.as_str(),
        resolver.local_appdata.as_str(),
        local_programs.as_str(),
        resolver.user_profile.as_str(),
        resolver.users_dir.as_str(),
        resolver.desktop.as_str(),
        resolver.documents.as_str(),
        resolver.downloads.as_str(),
    ];
    if shared_exact.contains(&norm.as_str()) {
        return false;
    }
    let forbidden_trees = [
        resolver.windir.clone(),
        resolver.temp.clone(),
        format!(r"{}\package cache", resolver.program_data),
        format!(r"{}\common files", resolver.program_files),
        format!(r"{}\common files", resolver.program_files_x86),
        format!(r"{}\windowsapps", resolver.program_files),
        format!(r"{}\microsoft\windows", resolver.program_data),
        format!(r"{}\microsoft\windows", resolver.appdata),
    ];
    !forbidden_trees.iter().any(|t| inside(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolver() -> PathResolver {
        PathResolver::for_sandbox(Path::new(r"C:\sbx"))
    }

    #[test]
    fn test_install_date() {
        assert_eq!(parse_install_date("19700101"), None); // before 1990: treated as bogus
        assert_eq!(parse_install_date("20240315"), Some(1_710_460_800_000));
        assert_eq!(parse_install_date("2024-03-15"), Some(1_710_460_800_000));
        assert_eq!(parse_install_date("2024/03/15"), Some(1_710_460_800_000));
        assert_eq!(parse_install_date("2024-03/15"), None);
        assert_eq!(parse_install_date("20241345"), None);
    }

    #[test]
    fn test_folder_created_ms() {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        assert!(folder_created_ms(Path::new(&windir)).is_some());
        assert!(folder_created_ms(Path::new(r"C:\spacewise-does-not-exist-xyz")).is_none());
    }

    #[test]
    fn test_reasonable_install_dir() {
        let r = resolver();
        assert!(!is_reasonable_install_dir(Path::new(r"C:\"), &r));
        assert!(!is_reasonable_install_dir(
            Path::new(r"C:\sbx\fakeprogramfiles"),
            &r
        ));
        assert!(!is_reasonable_install_dir(
            Path::new(r"C:\sbx\fakewindows\system32"),
            &r
        ));
        assert!(!is_reasonable_install_dir(
            Path::new(r"C:\sbx\fakeprogramdata\Package Cache\{X}"),
            &r
        ));
        assert!(!is_reasonable_install_dir(Path::new(r"relative\dir"), &r));
        assert!(is_reasonable_install_dir(
            Path::new(r"C:\sbx\fakeprogramfiles\7-Zip"),
            &r
        ));
        assert!(is_reasonable_install_dir(
            Path::new(r"C:\sbx\fakeprofile\appdata\local\programs\Demo Notes"),
            &r
        ));
    }

    #[test]
    fn test_icon_and_kb() {
        assert_eq!(
            exe_from_icon(r#""C:\Program Files\App\app.exe",0"#),
            Some(PathBuf::from(r"C:\Program Files\App\app.exe"))
        );
        assert_eq!(exe_from_icon(r"C:\Windows\Installer\{X}\icon.ico"), None);
        assert!(is_kb_update("KB5034441"));
        assert!(!is_kb_update("KeePass"));
        assert!(is_kb_update(
            "Update for Windows 10 for x64-based Systems (KB4480730)"
        ));
    }

    #[test]
    fn test_read_installed_apps_is_read_only_and_sane() {
        // Reads the real registry (read-only). Every listed app must have a name and an id.
        let apps = read_installed_apps(&PathResolver::for_system());
        for a in &apps {
            assert!(!a.name.trim().is_empty());
            assert!(!a.id.is_empty());
            if let Some(dir) = &a.install_dir {
                assert!(dir.is_absolute());
            }
        }
    }
}
