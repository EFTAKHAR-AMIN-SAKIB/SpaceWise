use std::collections::HashSet;
use std::ffi::OsStr;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use sysinfo::{ProcessesToUpdate, System};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_SUCCESS};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FindClose, FindFirstFileW, GetCompressedFileSizeW, GetFileAttributesW,
    GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_OFFLINE,
    FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_RECALL_ON_OPEN,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, INVALID_FILE_ATTRIBUTES, INVALID_FILE_SIZE, OPEN_EXISTING,
    WIN32_FIND_DATAW,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures,
    FOLDERID_Videos, SHEmptyRecycleBinW, SHGetKnownFolderPath, SHQueryRecycleBinW, ShellExecuteW,
    KF_FLAG_DEFAULT, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHQUERYRBINFO,
};

use crate::error::AppError;
use crate::models::RecycleBinInfo;

#[derive(Debug, Clone, Copy, Default)]
pub struct FileWinMeta {
    pub size_on_disk: u64,
    pub is_reparse_point: bool,
    pub is_cloud_placeholder: bool,
    pub hardlink_key: Option<(u32, u64)>,
}

fn to_wide_path(path: &Path) -> Vec<u16> {
    let raw = path.as_os_str();
    let len_chars = raw.len();
    let s = path.to_string_lossy();
    if len_chars >= 248 && !s.starts_with(r"\\?\") && !s.starts_with(r"\\.\") {
        let prefixed = if let Some(rest) = s.strip_prefix(r"\\") {
            format!(r"\\?\UNC\{rest}")
        } else {
            format!(r"\\?\{s}")
        };
        return OsStr::new(&prefixed)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
    }
    raw.encode_wide().chain(std::iter::once(0)).collect()
}

pub const IO_REPARSE_TAG_MOUNT_POINT: u32 = 0xA000_0003;
pub const IO_REPARSE_TAG_SYMLINK: u32 = 0xA000_000C;
pub const IO_REPARSE_TAG_APPEXECLINK: u32 = 0x8000_001B;

/// Cloud Files (OneDrive "Files On-Demand" etc.) tags: IO_REPARSE_TAG_CLOUD and CLOUD_1..CLOUD_F.
pub fn is_cloud_reparse_tag(tag: u32) -> bool {
    (tag & 0xFFFF_0FFF) == 0x9000_001A
}

/// Decides whether a reparse point must be treated as a junction/link (not descended into and
/// Locked by the HardGuard). Only Cloud Files placeholders are treated as normal items; every
/// other tag — mount points, symlinks, app exec links, unknown/unreadable tags — stays
/// conservative.
pub fn reparse_tag_needs_skip(tag: Option<u32>) -> bool {
    match tag {
        Some(t) if is_cloud_reparse_tag(t) => false,
        Some(IO_REPARSE_TAG_MOUNT_POINT | IO_REPARSE_TAG_SYMLINK | IO_REPARSE_TAG_APPEXECLINK) => {
            true
        }
        // Any other (or unreadable) tag: conservative.
        _ => true,
    }
}

/// Reads the reparse tag of `path` (None when the path has no reparse point or cannot be read).
fn read_reparse_tag(wide: &[u16]) -> Option<u32> {
    let mut data = WIN32_FIND_DATAW::default();
    // SAFETY: wide is a null-terminated UTF-16 path and data is a valid out-pointer.
    let handle = unsafe { FindFirstFileW(PCWSTR(wide.as_ptr()), &mut data) }.ok()?;
    // SAFETY: handle came from a successful FindFirstFileW call and is closed exactly once.
    let _ = unsafe { FindClose(handle) };
    if (data.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0 {
        Some(data.dwReserved0)
    } else {
        None
    }
}

/// True when `attrs` carries a reparse point that SpaceWise must treat as a link/junction.
fn attrs_need_reparse_skip(wide: &[u16], attrs: u32) -> bool {
    if (attrs & FILE_ATTRIBUTE_REPARSE_POINT.0) == 0 {
        return false;
    }
    reparse_tag_needs_skip(read_reparse_tag(wide))
}

/// True for junctions, symlinks and other non-cloud reparse points (never descended, always
/// Locked). OneDrive/Cloud Files placeholders return false so they are scanned normally.
pub fn is_dir_reparse_point(path: &Path) -> bool {
    let wide = to_wide_path(path);
    // SAFETY: wide is null-terminated UTF-16 path.
    let attrs = unsafe { GetFileAttributesW(PCWSTR(wide.as_ptr())) };
    if attrs == INVALID_FILE_ATTRIBUTES {
        return false;
    }
    attrs_need_reparse_skip(&wide, attrs)
}

pub fn inspect_file(path: &Path, logical_size: u64, check_hardlinks: bool) -> FileWinMeta {
    let wide = to_wide_path(path);
    // SAFETY: wide is null-terminated UTF-16 path.
    let attrs = unsafe { GetFileAttributesW(PCWSTR(wide.as_ptr())) };
    if attrs == INVALID_FILE_ATTRIBUTES {
        return FileWinMeta {
            size_on_disk: logical_size,
            ..Default::default()
        };
    }

    let is_reparse_point = attrs_need_reparse_skip(&wide, attrs);
    let placeholder_mask = FILE_ATTRIBUTE_OFFLINE.0
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0
        | FILE_ATTRIBUTE_RECALL_ON_OPEN.0;
    let is_cloud_placeholder = (attrs & placeholder_mask) != 0;

    let size_on_disk = if is_cloud_placeholder {
        0
    } else {
        let mut high: u32 = 0;
        // SAFETY: wide is null-terminated and high points to a valid u32.
        let low = unsafe { GetCompressedFileSizeW(PCWSTR(wide.as_ptr()), Some(&mut high)) };
        if low == INVALID_FILE_SIZE {
            // SAFETY: thread-local last error check immediately after GetCompressedFileSizeW.
            let err = unsafe { GetLastError() };
            if err != ERROR_SUCCESS {
                logical_size
            } else {
                ((high as u64) << 32) | (low as u64)
            }
        } else {
            ((high as u64) << 32) | (low as u64)
        }
    };

    let hardlink_key = if check_hardlinks && !is_cloud_placeholder {
        query_hardlink_key(&wide)
    } else {
        None
    };

    FileWinMeta {
        size_on_disk,
        is_reparse_point,
        is_cloud_placeholder,
        hardlink_key,
    }
}

/// (volume serial, file index) for a file with more than one hard link; None otherwise.
pub fn hardlink_identity(path: &Path) -> Option<(u32, u64)> {
    query_hardlink_key(&to_wide_path(path))
}

fn query_hardlink_key(wide: &[u16]) -> Option<(u32, u64)> {
    // SAFETY: wide is null-terminated; opening metadata-only handle (0 desired access).
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }
    .ok()?;

    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: handle is valid and info is initialized.
    let res = unsafe { GetFileInformationByHandle(handle, &mut info) };
    // SAFETY: handle must be closed once after query.
    let _ = unsafe { CloseHandle(handle) };

    if res.is_ok() && info.nNumberOfLinks > 1 {
        let file_index = ((info.nFileIndexHigh as u64) << 32) | (info.nFileIndexLow as u64);
        Some((info.dwVolumeSerialNumber, file_index))
    } else {
        None
    }
}

pub fn detect_cloud_roots() -> Vec<String> {
    let mut roots = Vec::new();
    for var in ["OneDrive", "OneDriveCommercial", "OneDriveConsumer"] {
        if let Ok(val) = std::env::var(var) {
            push_if_exists(&mut roots, Path::new(&val));
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let base = Path::new(&profile);
        for folder in ["OneDrive", "Dropbox", "Google Drive"] {
            push_if_exists(&mut roots, &base.join(folder));
        }
    }
    roots
}

fn push_if_exists(out: &mut Vec<String>, p: &Path) {
    if p.exists() {
        let norm = p.to_string_lossy().to_lowercase();
        if !out.contains(&norm) {
            out.push(norm);
        }
    }
}

pub fn is_path_cloud_synced(path_lower: &str, cloud_roots: &[String]) -> bool {
    cloud_roots.iter().any(|root| path_lower.starts_with(root))
}

pub fn resolve_known_folder(name: &str) -> Option<PathBuf> {
    let folder_id = match name.to_lowercase().as_str() {
        "downloads" => &FOLDERID_Downloads,
        "pictures" => &FOLDERID_Pictures,
        "videos" => &FOLDERID_Videos,
        "music" => &FOLDERID_Music,
        "documents" => &FOLDERID_Documents,
        "desktop" => &FOLDERID_Desktop,
        _ => return None,
    };

    // SAFETY: folder_id is a static Windows GUID; returned PWSTR must be freed via CoTaskMemFree.
    let pwstr = unsafe { SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None) }.ok()?;
    let result = if pwstr.is_null() {
        None
    } else {
        // SAFETY: SHGetKnownFolderPath returns a null-terminated UTF-16 string.
        let slice = unsafe { pwstr.as_wide() };
        Some(PathBuf::from(std::ffi::OsString::from_wide(slice)))
    };
    // SAFETY: pointer allocated by SHGetKnownFolderPath must be freed with CoTaskMemFree.
    unsafe { CoTaskMemFree(Some(pwstr.0.cast())) };

    result.or_else(|| {
        std::env::var("USERPROFILE")
            .ok()
            .map(|p| PathBuf::from(p).join(name))
    })
}

pub fn get_running_process_names() -> HashSet<String> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);
    let mut names = HashSet::new();
    for proc_info in sys.processes().values() {
        let raw = proc_info.name().to_string_lossy().to_lowercase();
        if raw.is_empty() {
            continue;
        }
        names.insert(raw.clone());
        let stripped = raw.strip_suffix(".exe").unwrap_or(&raw).to_string();
        names.insert(stripped.clone());
        names.insert(format!("{stripped}.exe"));
    }
    names
}

pub fn find_running_app(candidates: &[&str], running: &HashSet<String>) -> Option<String> {
    for &cand in candidates {
        let lower = cand.to_lowercase();
        if running.contains(&lower) {
            return Some(cand.to_string());
        }
    }
    None
}

pub fn query_recycle_bin() -> Result<RecycleBinInfo, AppError> {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: info.cbSize is initialized to struct size; null root queries all drives.
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }
        .map_err(|e| AppError::Internal(format!("SHQueryRecycleBinW failed: {e}")))?;

    Ok(RecycleBinInfo {
        size_bytes: info.i64Size.max(0) as u64,
        item_count: info.i64NumItems.max(0) as u64,
    })
}

pub fn empty_recycle_bin() -> Result<(), AppError> {
    // This may run on a background worker thread: make sure COM is initialized there.
    // SAFETY: standard per-thread COM init; balanced with CoUninitialize only when it succeeded.
    let com_hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let res = empty_recycle_bin_inner();
    if com_hr.is_ok() {
        // SAFETY: balances the successful CoInitializeEx above on this same thread.
        unsafe { CoUninitialize() };
    }
    res
}

fn empty_recycle_bin_inner() -> Result<(), AppError> {
    let info = query_recycle_bin()?;
    if info.item_count == 0 && info.size_bytes == 0 {
        return Ok(());
    }
    // SAFETY: flags suppress UI confirmation/progress/sound since SpaceWise already confirmed.
    unsafe {
        SHEmptyRecycleBinW(
            None,
            PCWSTR::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    }
    .map_err(|e| AppError::Internal(format!("Could not empty the Recycle Bin ({e}).")))?;
    Ok(())
}

pub fn open_recycle_bin() -> Result<(), AppError> {
    Command::new("explorer.exe")
        .arg("shell:RecycleBinFolder")
        .spawn()?;
    Ok(())
}

pub fn is_elevated() -> bool {
    let mut token = windows::Win32::Foundation::HANDLE::default();
    // SAFETY: GetCurrentProcess returns a pseudo-handle; OpenProcessToken writes to `token`.
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if opened.is_err() {
        return false;
    }

    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned_len: u32 = 0;
    // SAFETY: token is valid and elevation buffer matches sizeof(TOKEN_ELEVATION).
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned_len,
        )
    };
    // SAFETY: close token handle once queried.
    let _ = unsafe { CloseHandle(token) };

    ok.is_ok() && elevation.TokenIsElevated != 0
}

pub fn relaunch_as_admin() -> Result<(), AppError> {
    let exe = std::env::current_exe()?;
    let exe_w: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let verb_w: Vec<u16> = OsStr::new("runas").encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: both strings are null-terminated UTF-16; SW_SHOWNORMAL = 1.
    let res = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(exe_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        )
    };
    if (res.0 as isize) <= 32 {
        return Err(AppError::Internal("UAC elevation cancelled or failed.".to_string()));
    }
    Ok(())
}

pub fn open_path_in_explorer(path: &Path) -> Result<(), AppError> {
    let path_str = path.to_string_lossy();
    if path.is_dir() && path_str.len() <= 3 {
        Command::new("explorer.exe").arg(path).spawn()?;
    } else {
        Command::new("explorer.exe")
            .arg(format!("/select,{path_str}"))
            .spawn()?;
    }
    Ok(())
}

/// Safely resolves a user-facing app name or process name to an allowlisted desktop executable.
/// System processes (`explorer.exe`, `svchost.exe`, etc.), SpaceWise, and Antigravity are NEVER allowed.
pub fn resolve_closable_app_exe(app_name: &str) -> Option<&'static str> {
    let norm = app_name
        .trim()
        .to_lowercase()
        .trim_end_matches(".exe")
        .to_string();
    match norm.as_str() {
        "chrome" | "google chrome" => Some("chrome.exe"),
        "msedge" | "edge" | "microsoft edge" => Some("msedge.exe"),
        "firefox" | "mozilla firefox" => Some("firefox.exe"),
        "brave" | "brave browser" => Some("brave.exe"),
        "opera" => Some("opera.exe"),
        "discord" => Some("Discord.exe"),
        "slack" => Some("slack.exe"),
        "spotify" => Some("Spotify.exe"),
        "code" | "vscode" | "vs code" | "visual studio code" => Some("Code.exe"),
        "cursor" => Some("Cursor.exe"),
        "ollama" | "ollama app" => Some("ollama.exe"),
        "docker" | "docker desktop" => Some("Docker Desktop.exe"),
        "steam" => Some("steam.exe"),
        "telegram" | "telegram desktop" => Some("Telegram.exe"),
        "notion" => Some("Notion.exe"),
        "postman" => Some("Postman.exe"),
        "teams" | "ms-teams" | "microsoft teams" => Some("ms-teams.exe"),
        "zoom" => Some("Zoom.exe"),
        _ => None,
    }
}

/// Closes an allowlisted desktop app cleanly after explicit user confirmation.
pub fn close_running_app(app_name: &str) -> Result<String, AppError> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let exe = resolve_closable_app_exe(app_name).ok_or_else(|| {
        AppError::InvalidInput(format!(
            "Closing '{app_name}' automatically is disabled for safety. Please close it manually."
        ))
    })?;

    let exe_stem = exe.trim_end_matches(".exe");
    let is_running = || {
        get_running_process_names()
            .iter()
            .any(|p| p.eq_ignore_ascii_case(exe) || p.eq_ignore_ascii_case(exe_stem))
    };
    // Polls until the app has exited or the timeout passes. Returns true when it exited.
    let wait_for_exit = |timeout: std::time::Duration| {
        let start = std::time::Instant::now();
        loop {
            if !is_running() {
                return true;
            }
            if start.elapsed() >= timeout {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    };

    if !is_running() {
        return Ok(format!("Closed {exe}"));
    }

    // Try graceful close first so apps can save tabs/state cleanly.
    let _ = Command::new("taskkill")
        .args(["/IM", exe, "/T"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;

    if wait_for_exit(std::time::Duration::from_secs(5)) {
        return Ok(format!("Closed {exe}"));
    }

    // Force-close lingering background helpers (Chrome, Discord, Electron) if still active.
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", exe, "/T"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if wait_for_exit(std::time::Duration::from_secs(2)) {
        return Ok(format!("Closed {exe}"));
    }

    Err(AppError::InvalidInput(format!(
        "{app_name} is still running. Please close it yourself and try again."
    )))
}

#[cfg(test)]
mod tests {
    use super::resolve_closable_app_exe;

    #[test]
    fn test_closable_app_allowlist_and_system_block() {
        assert_eq!(resolve_closable_app_exe("chrome"), Some("chrome.exe"));
        assert_eq!(resolve_closable_app_exe("Google Chrome"), Some("chrome.exe"));
        assert_eq!(resolve_closable_app_exe("Discord"), Some("Discord.exe"));
        assert_eq!(resolve_closable_app_exe("explorer"), None);
        assert_eq!(resolve_closable_app_exe("svchost.exe"), None);
        assert_eq!(resolve_closable_app_exe("spacewise"), None);
    }
}

#[cfg(test)]
mod reparse_tests {
    use super::*;

    #[test]
    fn test_reparse_tag_classification() {
        // Cloud Files placeholders (OneDrive) are scanned normally.
        assert!(is_cloud_reparse_tag(0x9000_001A));
        assert!(is_cloud_reparse_tag(0x9000_101A));
        assert!(is_cloud_reparse_tag(0x9000_F01A));
        assert!(!reparse_tag_needs_skip(Some(0x9000_001A)));
        assert!(!reparse_tag_needs_skip(Some(0x9000_701A)));

        // Junctions, symlinks and app exec links are skipped.
        assert!(reparse_tag_needs_skip(Some(IO_REPARSE_TAG_MOUNT_POINT)));
        assert!(reparse_tag_needs_skip(Some(IO_REPARSE_TAG_SYMLINK)));
        assert!(reparse_tag_needs_skip(Some(IO_REPARSE_TAG_APPEXECLINK)));
        assert!(!is_cloud_reparse_tag(IO_REPARSE_TAG_MOUNT_POINT));

        // Unknown / unreadable tags stay conservative.
        assert!(reparse_tag_needs_skip(Some(0x8000_0017))); // WOF
        assert!(reparse_tag_needs_skip(Some(0x8000_0013))); // dedup
        assert!(reparse_tag_needs_skip(None));
    }

    #[test]
    fn test_plain_sandbox_dir_is_not_reparse() {
        let dir = crate::sandbox::default_sandbox_root().join("reparse-plain-test");
        let _ = std::fs::create_dir_all(&dir);
        assert!(!is_dir_reparse_point(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
