//! "Is this app running?" and "When was it last used?" — read-only signals from Windows.
//!
//! * Running now: live process list (exe paths inside the app's folder).
//! * Last used: Windows' own Start-menu/taskbar launch history ("UserAssist", per user) and,
//!   when SpaceWise runs as administrator, the Prefetch folder. Both are best-effort: when
//!   neither has a record we say "No usage info" instead of guessing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use windows::core::GUID;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

use crate::apps::classify::{is_specific_token, normalize_token};
use crate::platform::registry::{Hive, RegKey};
use crate::rules::paths::normalize_path;

/// A running process (normalized exe path, file name, pid).
#[derive(Debug, Clone)]
pub struct RunningExe {
    pub path_norm: String,
    pub file_name: String,
    pub pid: u32,
}

/// Snapshot of running processes that expose their exe path.
pub fn running_exes() -> Vec<RunningExe> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
    );
    let own_pid = std::process::id();
    sys.processes()
        .iter()
        .filter_map(|(pid, p)| {
            let exe = p.exe()?;
            let pid = pid.as_u32();
            if pid == own_pid {
                return None;
            }
            Some(RunningExe {
                path_norm: normalize_path(exe),
                file_name: exe
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                pid,
            })
        })
        .collect()
}

/// True when `path` is `root` itself or inside it (both normalized, lowercase).
pub fn is_inside(path: &str, root: &str) -> bool {
    !root.is_empty() && (path == root || path.starts_with(&format!(r"{root}\")))
}

/// Unique exe names of processes running from inside `dir`.
pub fn running_in_dir(dir: &Path, running: &[RunningExe]) -> Vec<String> {
    let root = normalize_path(dir);
    let mut names: Vec<String> = running
        .iter()
        .filter(|r| is_inside(&r.path_norm, &root))
        .map(|r| r.file_name.clone())
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

/// Last-launch times keyed by normalized program path.
#[derive(Debug, Default, Clone)]
pub struct UsageIndex {
    /// Program launches by normalized exe path.
    entries: Vec<(String, i64)>,
    /// Shortcut / app-id launches by normalized name token ("firefox", "telegramdesktop").
    names: HashMap<String, i64>,
}

impl UsageIndex {
    pub fn from_entries(entries: Vec<(String, i64)>) -> Self {
        Self {
            entries,
            names: HashMap::new(),
        }
    }

    pub fn with_names(mut self, names: HashMap<String, i64>) -> Self {
        self.names = names;
        self
    }

    /// Latest launch of any program inside `dir`.
    pub fn last_used_in(&self, dir: &Path) -> Option<i64> {
        let root = normalize_path(dir);
        self.entries
            .iter()
            .filter(|(p, _)| is_inside(p, &root))
            .map(|(_, t)| *t)
            .max()
    }

    /// Latest launch from the app's folder or from a shortcut/app-id with exactly its name.
    pub fn last_used(&self, dir: Option<&Path>, tokens: &[String]) -> Option<i64> {
        let by_path = dir.and_then(|d| self.last_used_in(d));
        let by_name = tokens
            .iter()
            .filter_map(|t| self.names.get(t).copied())
            .max();
        by_path.max(by_name)
    }
}

/// Converts a Windows FILETIME (100 ns since 1601) into ms since 1970.
pub fn filetime_to_unix_ms(ft: u64) -> Option<i64> {
    const EPOCH_DIFF_MS: i64 = 11_644_473_600_000;
    if ft == 0 {
        return None;
    }
    let ms = i64::try_from(ft / 10_000).ok()? - EPOCH_DIFF_MS;
    // Ignore nonsense dates (before 2000 or in the far future).
    (946_684_800_000..4_102_444_800_000)
        .contains(&ms)
        .then_some(ms)
}

pub fn rot13(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a') + 13) % 26 + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A') + 13) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}

fn known_folder_path(guid_str: &str) -> Option<PathBuf> {
    let guid = GUID::try_from(guid_str).ok()?;
    // SAFETY: guid is a valid GUID; the returned PWSTR is freed with CoTaskMemFree below.
    let pwstr = unsafe { SHGetKnownFolderPath(&guid, KF_FLAG_DEFAULT, None) }.ok()?;
    let result = if pwstr.is_null() {
        None
    } else {
        // SAFETY: SHGetKnownFolderPath returns a null-terminated UTF-16 string.
        Some(PathBuf::from(String::from_utf16_lossy(unsafe {
            pwstr.as_wide()
        })))
    };
    // SAFETY: allocated by SHGetKnownFolderPath; must be freed exactly once.
    unsafe { CoTaskMemFree(Some(pwstr.0.cast())) };
    result
}

/// Turns a decoded UserAssist name into an absolute path, resolving `{KNOWNFOLDERID}\rest`.
fn resolve_userassist_path(
    decoded: &str,
    cache: &mut HashMap<String, Option<PathBuf>>,
) -> Option<PathBuf> {
    if let Some(rest) = decoded.strip_prefix('{') {
        let close = rest.find('}')?;
        let guid = &rest[..close];
        let tail = rest[close + 1..].trim_start_matches('\\');
        let base = cache
            .entry(guid.to_string())
            .or_insert_with(|| known_folder_path(guid))
            .clone()?;
        return Some(if tail.is_empty() {
            base
        } else {
            base.join(tail)
        });
    }
    let p = PathBuf::from(decoded);
    p.is_absolute().then_some(p)
}

/// Reads the per-user launch history Windows keeps for the Start menu and taskbar.
pub fn read_userassist() -> UsageIndex {
    const ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist";
    let Some(root) = RegKey::open(Hive::CurrentUser, ROOT) else {
        return UsageIndex::default();
    };
    let mut cache: HashMap<String, Option<PathBuf>> = HashMap::new();
    let mut entries: Vec<(String, i64)> = Vec::new();
    let mut names: HashMap<String, i64> = HashMap::new();
    for guid_key in root.subkey_names() {
        let Some(count) = root.open_sub(&format!(r"{guid_key}\Count")) else {
            continue;
        };
        for (name, data) in count.values() {
            // Windows 7+ format: 72 bytes, last-run FILETIME at offset 60.
            if data.len() < 68 {
                continue;
            }
            let mut ft_bytes = [0u8; 8];
            ft_bytes.copy_from_slice(&data[60..68]);
            let Some(ms) = filetime_to_unix_ms(u64::from_le_bytes(ft_bytes)) else {
                continue;
            };
            let decoded = rot13(&name);
            let lower = decoded.to_lowercase();
            if lower.ends_with(".exe") {
                if let Some(p) = resolve_userassist_path(&decoded, &mut cache) {
                    entries.push((normalize_path(&p), ms));
                }
            } else if let Some((family, _)) = decoded
                .split_once('!')
                .filter(|(f, _)| f.contains('_') && !f.contains('\\'))
            {
                let slot = names.entry(crate::apps::store::usage_token(family)).or_insert(ms);
                *slot = (*slot).max(ms);
            } else {
                for token in launch_name_tokens(&decoded) {
                    let slot = names.entry(token).or_insert(ms);
                    *slot = (*slot).max(ms);
                }
            }
        }
    }
    UsageIndex { entries, names }
}

/// Name tokens from a shortcut or app-id launch record:
/// `…\TaskBar\Firefox.lnk` → ["firefox"], `Telegram.TelegramDesktop` → ["telegram",
/// "telegramdesktop", "telegramtelegramdesktop"]. Store-app ids (`Family!App`) are ignored
/// here: `read_userassist` records them by package family.
pub fn launch_name_tokens(decoded: &str) -> Vec<String> {
    let lower = decoded.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    if lower.ends_with(".lnk") {
        let file = decoded.rsplit('\\').next().unwrap_or(decoded);
        let stem = &file[..file.len() - 4];
        let t = normalize_token(stem);
        if is_specific_token(&t) {
            out.push(t);
        }
    } else if !decoded.contains('\\') && !decoded.contains('!') && !decoded.contains(':') {
        for part in decoded.split(['.', '_', ' ']) {
            let t = normalize_token(part);
            if is_specific_token(&t) && !out.contains(&t) {
                out.push(t);
            }
        }
        let whole = normalize_token(decoded);
        if is_specific_token(&whole) && !out.contains(&whole) {
            out.push(whole);
        }
    }
    out
}

/// The names under which Windows may have recorded launches of this app.
pub fn usage_tokens(rec: &crate::apps::model::AppRecord) -> Vec<String> {
    match rec.store_family() {
        Some(family) => vec![crate::apps::store::usage_token(family)],
        None => crate::apps::leftovers::record_tokens(rec),
    }
}

/// Program names that are too generic to tell apps apart in Prefetch.
fn is_generic_exe(name_lower: &str) -> bool {
    const PARTS: &[&str] = &[
        "unins",
        "uninst",
        "update",
        "setup",
        "install",
        "crash",
        "helper",
        "elevat",
        "report",
        "service",
        "notification",
        "launcher",
        "maintenance",
        "squirrel",
        "vc_redist",
        "dotnet",
    ];
    PARTS.iter().any(|p| name_lower.contains(p))
}

/// Prefetch: `APP.EXE-1A2B3C4D.pf` modified time ≈ last run. Needs administrator rights;
/// returns an empty map when the folder cannot be read.
pub fn read_prefetch(windir: &Path) -> HashMap<String, i64> {
    let mut out: HashMap<String, i64> = HashMap::new();
    let Ok(rd) = std::fs::read_dir(windir.join("Prefetch")) else {
        return out;
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let Some(stem) = name.strip_suffix(".pf") else {
            continue;
        };
        let Some(dash) = stem.rfind('-') else {
            continue;
        };
        let exe = &stem[..dash];
        if !exe.ends_with(".exe") || is_generic_exe(exe) {
            continue;
        }
        let Some(ms) = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
        else {
            continue;
        };
        let slot = out.entry(exe.to_string()).or_insert(ms);
        *slot = (*slot).max(ms);
    }
    out
}

/// Latest Prefetch time among the app's own (non-generic) program names.
pub fn last_used_from_prefetch(
    exe_names: &[String],
    prefetch: &HashMap<String, i64>,
) -> Option<i64> {
    exe_names
        .iter()
        .map(|n| n.to_lowercase())
        .filter(|n| !is_generic_exe(n))
        .filter_map(|n| prefetch.get(&n).copied())
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rot13_and_filetime() {
        assert_eq!(
            rot13("P:\\Cebtenz Svyrf\\ncc.rkr"),
            "C:\\Program Files\\app.exe"
        );
        // 2024-01-01T00:00:00Z
        assert_eq!(
            filetime_to_unix_ms(133_485_408_000_000_000),
            Some(1_704_067_200_000)
        );
        assert_eq!(filetime_to_unix_ms(0), None);
    }

    #[test]
    fn test_usage_index_and_prefetch_match() {
        let idx = UsageIndex::from_entries(vec![
            (r"c:\apps\foo\foo.exe".into(), 10),
            (r"c:\apps\foo\bin\tool.exe".into(), 30),
            (r"c:\apps\foobar\foobar.exe".into(), 99),
        ]);
        assert_eq!(idx.last_used_in(Path::new(r"C:\Apps\Foo")), Some(30));
        assert_eq!(idx.last_used_in(Path::new(r"C:\Apps\Nope")), None);

        let mut pf = HashMap::new();
        pf.insert("foo.exe".to_string(), 50);
        pf.insert("update.exe".to_string(), 999);
        let names = vec!["Foo.exe".to_string(), "Update.exe".to_string()];
        assert_eq!(last_used_from_prefetch(&names, &pf), Some(50));
    }

    #[test]
    fn test_launch_name_tokens() {
        assert_eq!(
            launch_name_tokens(r"{9E3995AB-1F9C-4F13-B827-48B24B6C7174}\TaskBar\Firefox.lnk"),
            vec!["firefox"]
        );
        assert_eq!(
            launch_name_tokens("Telegram.TelegramDesktop"),
            vec!["telegram", "telegramdesktop", "telegramtelegramdesktop"]
        );
        assert!(launch_name_tokens("Microsoft.WindowsStore_8wekyb3d8bbwe!App").is_empty());
        assert!(launch_name_tokens(r"C:\Users\x\Desktop\Work - Chrome.lnk") == vec!["workchrome"]);
        let mut names = HashMap::new();
        names.insert("firefox".to_string(), 77);
        let idx = UsageIndex::from_entries(vec![]).with_names(names);
        assert_eq!(
            idx.last_used(None, &["mozillafirefox".into(), "firefox".into()]),
            Some(77)
        );
        assert_eq!(idx.last_used(None, &["chrome".into()]), None);
    }

    #[test]
    fn test_userassist_and_processes_read_only() {
        // Both only read live Windows state; they must never panic.
        let _ = read_userassist();
        let exes = running_exes();
        assert!(exes.iter().all(|e| !e.path_norm.is_empty()));
    }
}
