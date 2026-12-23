//! Starts an app's OFFICIAL uninstaller (exactly like "Settings → Apps → Uninstall").
//! SpaceWise never removes program files itself; the app's own uninstaller does that.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::apps::model::{AppRecord, UninstallMethod};
use crate::error::AppError;

/// Splits a registry command line into (program, arguments).
/// Handles `"C:\a b\unins000.exe" /x` and unquoted `C:\a b\uninstall.exe /S`.
pub fn parse_command_line(cmd: &str) -> Option<(PathBuf, String)> {
    let cmd = cmd.trim();
    if cmd.is_empty() {
        return None;
    }
    let (exe, args) = if let Some(rest) = cmd.strip_prefix('"') {
        let end = rest.find('"')?;
        (rest[..end].to_string(), rest[end + 1..].trim().to_string())
    } else {
        let lower = cmd.to_lowercase();
        match find_exe_end(&lower) {
            Some(end) => (cmd[..end].to_string(), cmd[end..].trim().to_string()),
            None => match cmd.find(' ') {
                Some(sp) => (cmd[..sp].to_string(), cmd[sp + 1..].trim().to_string()),
                None => (cmd.to_string(), String::new()),
            },
        }
    };
    let exe = exe.trim().to_string();
    if exe.is_empty() {
        return None;
    }
    Some((PathBuf::from(exe), args))
}

/// Byte index just after the first ".exe" that ends a token (followed by space or end).
fn find_exe_end(lower: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(pos) = lower[from..].find(".exe") {
        let end = from + pos + 4;
        if end == lower.len() || lower.as_bytes()[end] == b' ' {
            return Some(end);
        }
        from = end;
    }
    None
}

/// Extracts a Windows Installer product code like `{12345678-1234-1234-1234-123456789ABC}`.
pub fn msi_product_code_from(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(off) = text[i..].find('{') {
        let start = i + off;
        let end = start + 38;
        if end <= bytes.len() && bytes[end - 1] == b'}' {
            let candidate = &text[start..end];
            if is_guid_braced(candidate) {
                return Some(candidate.to_uppercase());
            }
        }
        i = start + 1;
    }
    None
}

fn is_guid_braced(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 38 || b[0] != b'{' || b[37] != b'}' {
        return false;
    }
    b[1..37].iter().enumerate().all(|(i, c)| match i {
        8 | 13 | 18 | 23 => *c == b'-',
        _ => c.is_ascii_hexdigit(),
    })
}

/// The exact program + arguments SpaceWise will start for this app.
pub fn build_uninstall_command(
    rec: &AppRecord,
    windir: &Path,
) -> Result<(PathBuf, String), AppError> {
    match rec.method {
        UninstallMethod::Msi => {
            let code = rec
                .msi_product_code
                .as_deref()
                .filter(|c| is_guid_braced(c))
                .ok_or_else(|| {
                    AppError::InvalidInput("This app has no valid Windows Installer code.".into())
                })?;
            Ok((
                windir.join("System32").join("msiexec.exe"),
                format!("/x {code}"),
            ))
        }
        UninstallMethod::Program => {
            let cmd = rec.uninstall_cmd.as_deref().ok_or_else(|| {
                AppError::InvalidInput("This app has no uninstaller registered.".into())
            })?;
            let (exe, args) = parse_command_line(cmd).ok_or_else(|| {
                AppError::InvalidInput("The uninstaller command could not be read.".into())
            })?;
            let exe = if exe.is_absolute() {
                exe
            } else {
                // Bare names (e.g. "rundll32.exe") are only allowed from System32.
                let candidate = windir.join("System32").join(&exe);
                if !candidate.is_file() {
                    return Err(AppError::InvalidInput(
                        "The uninstaller program could not be found.".into(),
                    ));
                }
                candidate
            };
            if !exe.is_file() {
                return Err(AppError::InvalidInput(
                    "The app's uninstaller is missing. It may already be removed, or you can try \"Repair\" from the app's installer first.".into(),
                ));
            }
            Ok((exe, args))
        }
        UninstallMethod::Demo | UninstallMethod::Store | UninstallMethod::None => Err(AppError::InvalidInput(
            "This app cannot be uninstalled from SpaceWise.".into(),
        )),
    }
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// Starts the uninstaller and returns right away. Windows shows its normal permission (UAC)
/// prompt when the uninstaller needs it.
pub fn launch_uninstaller(exe: &Path, args: &str) -> Result<(), AppError> {
    // SAFETY: per-thread COM init for ShellExecuteEx; balanced below only when it succeeded.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let res = launch_inner(exe, args);
    if com.is_ok() {
        // SAFETY: balances the successful CoInitializeEx on this same thread.
        unsafe { CoUninitialize() };
    }
    res
}

fn launch_inner(exe: &Path, args: &str) -> Result<(), AppError> {
    let file_w = wide(exe.as_os_str());
    let args_w = wide(OsStr::new(args));
    let dir_w = exe.parent().map(|p| wide(p.as_os_str()));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file_w.as_ptr()),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(args_w.as_ptr())
        },
        lpDirectory: dir_w
            .as_ref()
            .map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: all strings are null-terminated UTF-16 buffers that outlive the call.
    let result = unsafe { ShellExecuteExW(&mut info) };
    if !info.hProcess.is_invalid() && !info.hProcess.0.is_null() {
        // SAFETY: we asked for the process handle and do not need it: close it once.
        let _ = unsafe { CloseHandle(info.hProcess) };
    }
    result.map_err(|e| {
        if e.code() == ERROR_CANCELLED.to_hresult() {
            AppError::InvalidInput(
                "You cancelled the Windows permission prompt, so nothing was uninstalled.".into(),
            )
        } else {
            AppError::Internal(format!("Could not start the uninstaller ({e})."))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_command_line() {
        let (exe, args) =
            parse_command_line(r#""C:\Program Files\7-Zip\Uninstall.exe""#).expect("quoted");
        assert_eq!(exe, PathBuf::from(r"C:\Program Files\7-Zip\Uninstall.exe"));
        assert_eq!(args, "");

        let (exe, args) =
            parse_command_line(r"C:\Program Files\My App\unins000.exe /SILENT").expect("unquoted");
        assert_eq!(exe, PathBuf::from(r"C:\Program Files\My App\unins000.exe"));
        assert_eq!(args, "/SILENT");

        let (exe, args) =
            parse_command_line(r#""C:\Users\x\AppData\Local\Discord\Update.exe" --uninstall"#)
                .expect("squirrel");
        assert!(exe.ends_with("Update.exe"));
        assert_eq!(args, "--uninstall");

        let (exe, args) =
            parse_command_line("MsiExec.exe /X{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}")
                .expect("msi");
        assert_eq!(exe, PathBuf::from("MsiExec.exe"));
        assert!(args.starts_with("/X{"));
        assert!(parse_command_line("   ").is_none());
    }

    #[test]
    fn test_msi_code() {
        assert_eq!(
            msi_product_code_from("MsiExec.exe /I{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}")
                .as_deref(),
            Some("{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}")
        );
        assert_eq!(msi_product_code_from("{not-a-guid}"), None);
        // Injection attempts are rejected (only a strict GUID is ever passed to msiexec).
        assert_eq!(
            msi_product_code_from("{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEE&} & calc"),
            None
        );
    }
}
