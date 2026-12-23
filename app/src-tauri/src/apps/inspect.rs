//! Read-only, offline inspection of an installed app's background activity, startup entries,
//! Windows services/drivers, privacy permissions, and firewall rules.
//!
//! Zero registry writes, zero network calls, zero file changes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::apps::classify::normalize_token;
use crate::apps::leftovers::record_tokens;
use crate::apps::model::{
    AppDetails, AppFirewallAccess, AppPrivacyAccess, AppRecord, AppServiceItem, AppStartupItem,
    PrivacyCapability, ServiceStartType, SignatureStatus, StartupLocation,
};
use crate::apps::signature::{main_exe_for_app, verify_exe_signature};
use crate::apps::uninstall::parse_command_line;
use crate::apps::usage::{is_inside, running_in_dir, RunningExe};
use crate::platform::registry::{expand_env_vars, filetime_to_unix_ms, Hive, RegKey};
use crate::rules::paths::{normalize_path, PathResolver};

#[derive(Debug, Clone)]
struct StartupEntryRaw {
    name: String,
    location: StartupLocation,
    exe_norm: Option<String>,
    shortcut_stem_token: Option<String>,
    enabled: bool,
}

#[derive(Debug, Clone)]
struct ServiceEntryRaw {
    name: String,
    display_name: String,
    exe_norm: String,
    start_type: ServiceStartType,
    is_driver: bool,
    runs_as_system: bool,
}

#[derive(Debug, Clone)]
struct PrivacyAccessRaw {
    capability: PrivacyCapability,
    exe_norm: String,
    last_used_ms: Option<i64>,
    in_use_now: bool,
}

#[derive(Debug, Clone)]
struct FirewallRuleRaw {
    exe_norm: String,
    inbound: bool,
}

/// Cached read-only snapshot of Windows startup, services, privacy history, and firewall rules.
/// Rebuilt whenever the user refreshes the Apps list.
#[derive(Debug, Clone)]
pub struct SystemInspectionSnapshot {
    windir_norm: String,
    startup_entries: Vec<StartupEntryRaw>,
    services: Vec<ServiceEntryRaw>,
    privacy_entries: Vec<PrivacyAccessRaw>,
    firewall_entries: Vec<FirewallRuleRaw>,
}

impl SystemInspectionSnapshot {
    pub fn capture(resolver: &PathResolver) -> Self {
        let windir_norm = resolver.windir.clone();
        Self {
            startup_entries: read_startup_entries(resolver),
            services: read_services(&windir_norm),
            privacy_entries: read_privacy_access(),
            firewall_entries: read_firewall_rules(&windir_norm),
            windir_norm,
        }
    }

    #[cfg(test)]
    fn empty_for_test(windir_norm: &str) -> Self {
        Self {
            windir_norm: windir_norm.to_lowercase(),
            startup_entries: Vec::new(),
            services: Vec::new(),
            privacy_entries: Vec::new(),
            firewall_entries: Vec::new(),
        }
    }
}

/// Inspects a single app against the cached system snapshot and live running processes.
pub fn inspect_app(
    app: &AppRecord,
    snapshot: &SystemInspectionSnapshot,
    running: &[RunningExe],
) -> AppDetails {
    if app.is_demo() {
        return demo_details(app, running);
    }

    let running_processes = app
        .install_dir
        .as_deref()
        .map(|d| running_in_dir(d, running))
        .unwrap_or_default();

    let main_exe = main_exe_for_app(app, &snapshot.windir_norm);
    let main_exe_path = main_exe.as_ref().map(|(p, _)| p.clone());
    let mut known_exes: Vec<String> = Vec::new();
    if let Some(p) = &main_exe_path {
        let norm = normalize_path(p);
        if !is_inside(&norm, &snapshot.windir_norm) {
            known_exes.push(norm);
        }
    }
    if let Some(icon) = app.display_icon.as_deref() {
        if let Some((p, _)) = crate::apps::icons::parse_icon_location(icon) {
            if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
                let norm = normalize_path(&p);
                if !is_inside(&norm, &snapshot.windir_norm) && !known_exes.contains(&norm) {
                    known_exes.push(norm);
                }
            }
        }
    }

    let store_key = app.store_family().map(crate::apps::store::usage_token);
    let can_inspect = app.install_dir.is_some() || !known_exes.is_empty();
    let install_dir_norm = app.install_dir.as_deref().map(normalize_path);
    let tokens = record_tokens(app);

    let matches_exe = |exe_norm: &str| -> bool {
        if exe_norm.is_empty() || is_inside(exe_norm, &snapshot.windir_norm) {
            return false;
        }
        if let Some(dir) = install_dir_norm.as_deref() {
            if is_inside(exe_norm, dir) {
                return true;
            }
        }
        known_exes.iter().any(|k| k == exe_norm)
    };

    // 1. Startup items (deduplicated by location + name)
    let mut startup_items: Vec<AppStartupItem> = Vec::new();
    for entry in &snapshot.startup_entries {
        let matched = match entry.exe_norm.as_deref() {
            Some(exe) => matches_exe(exe),
            None => entry
                .shortcut_stem_token
                .as_deref()
                .is_some_and(|tok| !tok.is_empty() && tokens.contains(&tok.to_string())),
        };
        if !matched {
            continue;
        }
        let dup = startup_items.iter().any(|existing| {
            existing.location == entry.location && existing.name.eq_ignore_ascii_case(&entry.name)
        });
        if !dup {
            startup_items.push(AppStartupItem {
                name: entry.name.clone(),
                location: entry.location,
                enabled: entry.enabled,
            });
        }
    }

    if let Some(family) = app.store_family() {
        for (name, enabled) in crate::apps::store::startup_tasks(family) {
            // Some apps register their task under a bare GUID: show the app's name instead.
            let is_guid = name.len() == 36 && name.matches('-').count() == 4;
            startup_items.push(AppStartupItem {
                name: if is_guid { app.name.clone() } else { name },
                location: StartupLocation::StoreTask,
                enabled,
            });
        }
    }

    // 2. Background Windows services & kernel drivers
    let mut services: Vec<AppServiceItem> = snapshot
        .services
        .iter()
        .filter(|s| matches_exe(&s.exe_norm))
        .map(|s| AppServiceItem {
            name: s.name.clone(),
            display_name: s.display_name.clone(),
            start_type: s.start_type,
            is_driver: s.is_driver,
            runs_as_system: s.runs_as_system,
        })
        .collect();
    services.sort_by_key(|s| s.display_name.to_lowercase());

    // 3. Privacy capabilities (merged per capability)
    let mut privacy_map: HashMap<PrivacyCapability, (Option<i64>, bool)> = HashMap::new();
    for entry in &snapshot.privacy_entries {
        if !matches_exe(&entry.exe_norm) && store_key.as_deref() != Some(&entry.exe_norm) {
            continue;
        }
        let slot = privacy_map.entry(entry.capability).or_insert((None, false));
        slot.0 = match (slot.0, entry.last_used_ms) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        // Windows leaves "still in use" behind when an app crashes: only believe it while the
        // app is really running.
        slot.1 |= entry.in_use_now && !running_processes.is_empty();
    }
    let mut privacy_access: Vec<AppPrivacyAccess> = privacy_map
        .into_iter()
        .map(|(capability, (last_used_ms, in_use_now))| AppPrivacyAccess {
            capability,
            last_used_ms,
            in_use_now,
        })
        .collect();
    privacy_access.sort_by_key(|p| (!p.in_use_now, std::cmp::Reverse(p.last_used_ms.unwrap_or(0))));

    // 4. Firewall allow rules
    let mut firewall = AppFirewallAccess::default();
    for rule in &snapshot.firewall_entries {
        if !matches_exe(&rule.exe_norm) {
            continue;
        }
        if rule.inbound {
            firewall.inbound_allow_count += 1;
        } else {
            firewall.outbound_allow_count += 1;
        }
    }

    // 5. Offline Authenticode signature verification
    let (signature_status, signature_signer) = match &main_exe {
        // Windows only installs Store packages whose Store signature is intact.
        _ if app.store_family().is_some() => {
            (SignatureStatus::Verified, Some("Microsoft Store".to_string()))
        }
        Some((path, is_main)) => match verify_exe_signature(path) {
            // An unsigned uninstaller says nothing about the app itself.
            (SignatureStatus::Unsigned, _) if !is_main => (SignatureStatus::Unknown, None),
            result => result,
        },
        None => (SignatureStatus::Unknown, None),
    };

    let has_admin_service = services.iter().any(|s| {
        s.start_type != ServiceStartType::Disabled && (s.runs_as_system || s.is_driver)
    });

    AppDetails {
        id: app.id.clone(),
        running: !running_processes.is_empty(),
        running_processes,
        startup_items,
        services,
        privacy_access,
        firewall,
        signature_status,
        signature_signer,
        main_exe: main_exe_path.map(|p| p.to_string_lossy().to_string()),
        can_inspect,
        has_system_scope: !app.per_user(),
        has_admin_service,
    }
}

fn demo_details(app: &AppRecord, running: &[RunningExe]) -> AppDetails {
    let running_processes = app
        .install_dir
        .as_deref()
        .map(|d| running_in_dir(d, running))
        .unwrap_or_default();
    AppDetails {
        id: app.id.clone(),
        running: !running_processes.is_empty(),
        running_processes,
        startup_items: vec![AppStartupItem {
            name: "Demo Notes".to_string(),
            location: StartupLocation::CurrentUserRun,
            enabled: true,
        }],
        services: Vec::new(),
        privacy_access: vec![AppPrivacyAccess {
            capability: PrivacyCapability::Microphone,
            last_used_ms: app.install_date_ms,
            in_use_now: false,
        }],
        firewall: AppFirewallAccess {
            inbound_allow_count: 0,
            outbound_allow_count: 1,
        },
        signature_status: SignatureStatus::Unsigned,
        signature_signer: None,
        main_exe: app
            .install_dir
            .as_ref()
            .map(|d| d.join("DemoNotes.exe").to_string_lossy().to_string()),
        can_inspect: true,
        has_system_scope: false,
        has_admin_service: false,
    }
}

/// Windows `StartupApproved` values are binary blobs whose first byte is even when enabled
/// (commonly `0x02` / `0x06`) and odd when disabled (commonly `0x03`).
pub(crate) fn parse_startup_approved(bytes: &[u8]) -> bool {
    match bytes.first() {
        Some(first) => first % 2 == 0,
        None => true,
    }
}

fn read_approved_map(hive: Hive, subkey: &str) -> HashMap<String, bool> {
    let mut map = HashMap::new();
    let Some(key) = RegKey::open(hive, subkey) else {
        return map;
    };
    for (name, data) in key.values() {
        map.insert(name.to_lowercase(), parse_startup_approved(&data));
    }
    map
}

fn read_startup_entries(resolver: &PathResolver) -> Vec<StartupEntryRaw> {
    let mut out = Vec::new();
    let sources = [
        (
            Hive::CurrentUser,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            StartupLocation::CurrentUserRun,
        ),
        (
            Hive::LocalMachine64,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            StartupLocation::AllUsersRun,
        ),
        (
            Hive::LocalMachine32,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
            StartupLocation::AllUsersRun,
        ),
    ];

    for (hive, run_key, approved_key, location) in sources {
        let Some(key) = RegKey::open(hive, run_key) else {
            continue;
        };
        // Windows keeps the on/off switches of 32-bit entries (`Run32`) in the 64-bit view.
        let approved_hive = match hive {
            Hive::LocalMachine32 => Hive::LocalMachine64,
            other => other,
        };
        let approved = read_approved_map(approved_hive, approved_key);
        for (name, cmd) in key.string_values() {
            let expanded = expand_env_vars(&cmd);
            let exe_norm = parse_command_line(&expanded).map(|(p, _)| normalize_path(&p));
            let enabled = approved
                .get(&name.to_lowercase())
                .copied()
                .unwrap_or(true);
            out.push(StartupEntryRaw {
                name,
                location,
                exe_norm,
                shortcut_stem_token: None,
                enabled,
            });
        }
    }

    let folders = [
        (
            Hive::CurrentUser,
            format!(r"{}\microsoft\windows\start menu\programs\startup", resolver.appdata),
        ),
        (
            Hive::LocalMachine64,
            format!(
                r"{}\microsoft\windows\start menu\programs\startup",
                resolver.program_data
            ),
        ),
    ];
    for (hive, folder) in folders {
        let approved = read_approved_map(
            hive,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        );
        let Ok(rd) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else {
                continue;
            };
            if file_name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| file_name.clone());
            let tok = normalize_token(&stem);
            let enabled = approved
                .get(&file_name.to_lowercase())
                .copied()
                .unwrap_or(true);
            out.push(StartupEntryRaw {
                name: stem,
                location: StartupLocation::StartupFolder,
                exe_norm: None,
                shortcut_stem_token: (!tok.is_empty()).then_some(tok),
                enabled,
            });
        }
    }

    out
}

fn normalize_service_image_path(raw: &str, windir_norm: &str) -> Option<String> {
    let mut s = expand_env_vars(raw).trim().to_string();
    if let Some(rest) = s.strip_prefix(r"\??\") {
        s = rest.to_string();
    } else if s.len() >= 12 && s[..12].eq_ignore_ascii_case(r"\systemroot\") {
        s = format!(r"{windir_norm}\{}", &s[12..]);
    } else if s.len() >= 9 && s[..9].eq_ignore_ascii_case(r"system32\") {
        s = format!(r"{windir_norm}\{s}");
    }
    let path = parse_command_line(&s)
        .map(|(p, _)| p)
        .unwrap_or_else(|| PathBuf::from(s.trim_matches('"')));
    if !path.is_absolute() {
        return None;
    }
    Some(normalize_path(&path))
}

fn read_services(windir_norm: &str) -> Vec<ServiceEntryRaw> {
    let Some(root) = RegKey::open(
        Hive::LocalMachine64,
        r"SYSTEM\CurrentControlSet\Services",
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for name in root.subkey_names() {
        let Some(key) = root.open_sub(&name) else {
            continue;
        };
        let Some(image_path) = key.get_string("ImagePath") else {
            continue;
        };
        let Some(exe_norm) = normalize_service_image_path(&image_path, windir_norm) else {
            continue;
        };
        if is_inside(&exe_norm, windir_norm) {
            continue;
        }
        let svc_type = key.get_dword("Type").unwrap_or(0);
        let is_driver = svc_type == 1 || svc_type == 2;
        let start_type = match key.get_dword("Start") {
            Some(0..=2) => ServiceStartType::Auto,
            Some(3) => ServiceStartType::Manual,
            Some(4) => ServiceStartType::Disabled,
            _ => ServiceStartType::Other,
        };
        let obj = key.get_string("ObjectName").unwrap_or_default().to_lowercase();
        let runs_as_system = is_driver || obj == "localsystem" || obj == r".\localsystem";
        let display_name = key
            .get_string("DisplayName")
            .filter(|d| !d.starts_with('@'))
            .unwrap_or_else(|| name.clone());

        out.push(ServiceEntryRaw {
            name,
            display_name,
            exe_norm,
            start_type,
            is_driver,
            runs_as_system,
        });
    }
    out
}

fn map_privacy_capability(name: &str) -> Option<PrivacyCapability> {
    match name {
        "webcam" => Some(PrivacyCapability::Camera),
        "microphone" => Some(PrivacyCapability::Microphone),
        "location" => Some(PrivacyCapability::Location),
        "contacts" => Some(PrivacyCapability::Contacts),
        "graphicsCaptureWithoutBorder" | "graphicsCaptureProgrammatic" => {
            Some(PrivacyCapability::ScreenCapture)
        }
        "passkeys" | "passkeysEnumeration" => Some(PrivacyCapability::Passkeys),
        "documentsLibrary"
        | "picturesLibrary"
        | "videosLibrary"
        | "broadFileSystemAccess" => Some(PrivacyCapability::Files),
        _ => None,
    }
}

pub(crate) fn decode_nonpackaged_key(subkey_name: &str) -> String {
    normalize_path(Path::new(&subkey_name.replace('#', r"\")))
}

fn read_privacy_access() -> Vec<PrivacyAccessRaw> {
    const ROOT: &str =
        r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
    const CAPS: &[&str] = &[
        "webcam",
        "microphone",
        "location",
        "contacts",
        "graphicsCaptureWithoutBorder",
        "graphicsCaptureProgrammatic",
        "passkeys",
        "passkeysEnumeration",
        "documentsLibrary",
        "picturesLibrary",
        "videosLibrary",
        "broadFileSystemAccess",
    ];
    let mut out = Vec::new();
    for hive in [Hive::CurrentUser, Hive::LocalMachine64] {
        for cap_name in CAPS {
            let Some(capability) = map_privacy_capability(cap_name) else {
                continue;
            };
            // Desktop programs are listed by path under `NonPackaged`, Store apps by family name.
            let mut entries: Vec<(String, RegKey)> = Vec::new();
            if let Some(cap) = RegKey::open(hive, &format!(r"{ROOT}\{cap_name}")) {
                for sub in cap.subkey_names() {
                    if let Some(k) = cap.open_sub(&sub) {
                        entries.push((crate::apps::store::usage_token(&sub), k));
                    }
                }
                if let Some(np) = cap.open_sub("NonPackaged") {
                    for sub in np.subkey_names() {
                        if let Some(k) = np.open_sub(&sub) {
                            entries.push((decode_nonpackaged_key(&sub), k));
                        }
                    }
                }
            }
            for (exe_norm, entry_key) in entries {
                let start = entry_key.get_qword("LastUsedTimeStart").unwrap_or(0);
                let stop = entry_key.get_qword("LastUsedTimeStop").unwrap_or(0);
                let start_ms = filetime_to_unix_ms(start);
                let stop_ms = filetime_to_unix_ms(stop);
                let in_use_now = start > 0 && stop == 0;
                let last_used_ms = match (start_ms, stop_ms) {
                    (Some(a), Some(b)) => Some(a.max(b)),
                    (a, b) => a.or(b),
                };
                if last_used_ms.is_some() || in_use_now {
                    out.push(PrivacyAccessRaw {
                        capability,
                        exe_norm,
                        last_used_ms,
                        in_use_now,
                    });
                }
            }
        }
    }
    out
}

pub(crate) fn parse_firewall_rule(value: &str, windir_norm: &str) -> Option<(String, bool)> {
    let mut active = false;
    let mut allow = false;
    let mut dir_in: Option<bool> = None;
    let mut app_path: Option<&str> = None;

    for part in value.split('|') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        if k.eq_ignore_ascii_case("Active") {
            active = v.eq_ignore_ascii_case("TRUE");
        } else if k.eq_ignore_ascii_case("Action") {
            allow = v.eq_ignore_ascii_case("Allow");
        } else if k.eq_ignore_ascii_case("Dir") {
            dir_in = Some(v.eq_ignore_ascii_case("In"));
        } else if k.eq_ignore_ascii_case("App") {
            app_path = Some(v);
        }
    }
    if !active || !allow {
        return None;
    }
    let inbound = dir_in?;
    let raw_app = app_path?;
    let expanded = expand_env_vars(raw_app);
    let exe_norm = normalize_path(Path::new(expanded.trim()));
    if exe_norm.is_empty() || is_inside(&exe_norm, windir_norm) {
        return None;
    }
    Some((exe_norm, inbound))
}

fn read_firewall_rules(windir_norm: &str) -> Vec<FirewallRuleRaw> {
    let Some(key) = RegKey::open(
        Hive::LocalMachine64,
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules",
    ) else {
        return Vec::new();
    };
    key.string_values()
        .into_iter()
        .filter_map(|(_, rule)| {
            parse_firewall_rule(&rule, windir_norm).map(|(exe_norm, inbound)| FirewallRuleRaw {
                exe_norm,
                inbound,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::model::{AppKind, AppSource, InstallDateSource, UninstallMethod};
    use crate::models::Safety;

    fn fake_app(dir: &str) -> AppRecord {
        AppRecord {
            id: "hklm64:app".into(),
            source: AppSource::Registry {
                hive: Hive::LocalMachine64,
                key_name: "app".into(),
            },
            name: "MyApp".into(),
            publisher: Some("Acme".into()),
            version: Some("1.0".into()),
            install_date_ms: Some(1_700_000_000_000),
            install_date_source: InstallDateSource::Registry,
            updated_ms: None,
            install_dir: Some(PathBuf::from(dir)),
            display_icon: None,
            estimated_bytes: None,
            uninstall_cmd: None,
            msi_product_code: None,
            kind: AppKind::App,
            safety: Safety::Review,
            lock_reason: None,
            method: UninstallMethod::Program,
        }
    }

    #[test]
    fn test_parse_firewall_rule() {
        let rule_in = r"v2.33|Action=Allow|Active=TRUE|Dir=In|App=C:\Program Files\MyApp\app.exe|Name=MyApp|";
        assert_eq!(
            parse_firewall_rule(rule_in, r"c:\windows"),
            Some((r"c:\program files\myapp\app.exe".into(), true))
        );
        let rule_inactive = r"v2.33|Action=Allow|Active=FALSE|Dir=Out|App=C:\Program Files\MyApp\app.exe|";
        assert_eq!(parse_firewall_rule(rule_inactive, r"c:\windows"), None);
        let rule_block = r"v2.33|Action=Block|Active=TRUE|Dir=In|App=C:\Program Files\MyApp\app.exe|";
        assert_eq!(parse_firewall_rule(rule_block, r"c:\windows"), None);
        let rule_sys = r"v2.33|Action=Allow|Active=TRUE|Dir=Out|App=C:\Windows\System32\svchost.exe|";
        assert_eq!(parse_firewall_rule(rule_sys, r"c:\windows"), None);
    }

    #[test]
    fn test_startup_approved_and_nonpackaged_decode() {
        assert!(parse_startup_approved(&[0x02, 0x00, 0x00]));
        assert!(parse_startup_approved(&[0x06, 0x00, 0x00]));
        assert!(!parse_startup_approved(&[0x03, 0x00, 0x00]));
        assert!(parse_startup_approved(&[]));
        assert_eq!(
            decode_nonpackaged_key("C:#Program Files#MyApp#app.exe"),
            r"c:\program files\myapp\app.exe"
        );
    }

    #[test]
    fn test_inspect_app_strict_matching() {
        let mut snap = SystemInspectionSnapshot::empty_for_test(r"c:\windows");
        snap.startup_entries.push(StartupEntryRaw {
            name: "MyApp".into(),
            location: StartupLocation::CurrentUserRun,
            exe_norm: Some(r"c:\program files\myapp\myapp.exe".into()),
            shortcut_stem_token: None,
            enabled: true,
        });
        snap.startup_entries.push(StartupEntryRaw {
            name: "MyApp2".into(),
            location: StartupLocation::CurrentUserRun,
            exe_norm: Some(r"c:\program files\myapp2\myapp2.exe".into()),
            shortcut_stem_token: None,
            enabled: true,
        });
        snap.startup_entries.push(StartupEntryRaw {
            name: "SysSvc".into(),
            location: StartupLocation::AllUsersRun,
            exe_norm: Some(r"c:\windows\system32\svchost.exe".into()),
            shortcut_stem_token: None,
            enabled: true,
        });
        snap.privacy_entries.push(PrivacyAccessRaw {
            capability: PrivacyCapability::Camera,
            exe_norm: r"c:\program files\myapp\bin\cam.exe".into(),
            last_used_ms: Some(1_700_000_000_000),
            in_use_now: true,
        });
        snap.firewall_entries.push(FirewallRuleRaw {
            exe_norm: r"c:\program files\myapp\myapp.exe".into(),
            inbound: true,
        });
        snap.firewall_entries.push(FirewallRuleRaw {
            exe_norm: r"c:\program files\myapp2\myapp2.exe".into(),
            inbound: true,
        });

        let app = fake_app(r"C:\Program Files\MyApp");
        // A stale "in use" record of an app that isn't running is not shown as live.
        let stopped = inspect_app(&app, &snap, &[]);
        assert!(!stopped.privacy_access[0].in_use_now);
        let running = [RunningExe {
            path_norm: r"c:\program files\myapp\bin\cam.exe".into(),
            file_name: "cam.exe".into(),
            pid: 1,
        }];
        let details = inspect_app(&app, &snap, &running);
        assert_eq!(details.startup_items.len(), 1);
        assert_eq!(details.startup_items[0].name, "MyApp");
        assert_eq!(details.privacy_access.len(), 1);
        assert!(details.privacy_access[0].in_use_now);
        assert_eq!(details.firewall.inbound_allow_count, 1);
        assert_eq!(details.firewall.outbound_allow_count, 0);
        assert!(details.has_system_scope);
    }

    #[test]
    fn test_system_snapshot_capture_read_only() {
        let snap = SystemInspectionSnapshot::capture(&PathResolver::for_system());
        // Must never panic on a real Windows system.
        assert!(!snap.windir_norm.is_empty());
    }
}
