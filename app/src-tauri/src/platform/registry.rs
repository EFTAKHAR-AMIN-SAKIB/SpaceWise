//! Minimal, read-only Windows registry access.
//!
//! SpaceWise only ever READS the registry (installed-app list, Start-menu usage data).
//! There is intentionally no write/delete function here: "no registry cleaning" is a
//! non-negotiable product rule.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, FILETIME};
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegEnumValueW, RegGetValueW, RegOpenKeyExW, RegQueryInfoKeyW, HKEY,
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    REG_EXPAND_SZ, REG_SAM_FLAGS, REG_SZ, REG_VALUE_TYPE, RRF_NOEXPAND, RRF_RT_ANY,
    RRF_RT_REG_DWORD, RRF_RT_REG_QWORD,
};

/// Which registry hive + view a key lives in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hive {
    /// HKLM, 64-bit view.
    LocalMachine64,
    /// HKLM, 32-bit (WOW6432Node) view.
    LocalMachine32,
    /// HKCU (per-user).
    CurrentUser,
}

impl Hive {
    fn root(self) -> HKEY {
        match self {
            Hive::LocalMachine64 | Hive::LocalMachine32 => HKEY_LOCAL_MACHINE,
            Hive::CurrentUser => HKEY_CURRENT_USER,
        }
    }

    fn view(self) -> REG_SAM_FLAGS {
        match self {
            Hive::LocalMachine64 => KEY_WOW64_64KEY,
            Hive::LocalMachine32 => KEY_WOW64_32KEY,
            Hive::CurrentUser => REG_SAM_FLAGS(0),
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Hive::LocalMachine64 => "hklm64",
            Hive::LocalMachine32 => "hklm32",
            Hive::CurrentUser => "hkcu",
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// An open, read-only registry key. Closed automatically on drop.
pub struct RegKey {
    handle: HKEY,
    view: REG_SAM_FLAGS,
}

impl RegKey {
    /// Opens `path` under the hive for reading. Returns `None` when it does not exist
    /// or cannot be read.
    pub fn open(hive: Hive, path: &str) -> Option<Self> {
        Self::open_raw(hive.root(), path, hive.view())
    }

    fn open_raw(parent: HKEY, path: &str, view: REG_SAM_FLAGS) -> Option<Self> {
        let path_w = wide(path);
        let mut handle = HKEY::default();
        // SAFETY: path_w is null-terminated UTF-16; `handle` receives the opened key.
        let rc = unsafe {
            RegOpenKeyExW(
                parent,
                PCWSTR(path_w.as_ptr()),
                None,
                KEY_READ | view,
                &mut handle,
            )
        };
        if rc == ERROR_SUCCESS && !handle.is_invalid() {
            Some(Self { handle, view })
        } else {
            None
        }
    }

    /// Opens a direct sub key of this key (same registry view).
    pub fn open_sub(&self, name: &str) -> Option<Self> {
        Self::open_raw(self.handle, name, self.view)
    }

    /// Names of all direct sub keys.
    pub fn subkey_names(&self) -> Vec<String> {
        let mut out = Vec::new();
        // Registry key names are at most 255 characters.
        let mut buf = vec![0u16; 512];
        let mut index = 0u32;
        loop {
            let mut len = buf.len() as u32;
            // SAFETY: buf is a writable UTF-16 buffer of `len` characters.
            let rc = unsafe {
                RegEnumKeyExW(
                    self.handle,
                    index,
                    Some(PWSTR(buf.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            if rc == ERROR_SUCCESS {
                out.push(String::from_utf16_lossy(&buf[..len as usize]));
            } else if rc != ERROR_MORE_DATA {
                break;
            }
            index += 1;
            if index > 100_000 {
                break;
            }
        }
        out
    }

    /// Reads a REG_SZ / REG_EXPAND_SZ value (environment variables expanded).
    pub fn get_string(&self, name: &str) -> Option<String> {
        let name_w = wide(name);
        let mut size: u32 = 0;
        let mut kind = REG_VALUE_TYPE(0);
        // SAFETY: first call only queries the required byte size.
        let rc = unsafe {
            RegGetValueW(
                self.handle,
                PCWSTR::null(),
                PCWSTR(name_w.as_ptr()),
                RRF_RT_ANY | RRF_NOEXPAND,
                Some(&mut kind),
                None,
                Some(&mut size),
            )
        };
        if rc != ERROR_SUCCESS || (kind != REG_SZ && kind != REG_EXPAND_SZ) || size == 0 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize / 2) + 2];
        let mut size2 = (buf.len() * 2) as u32;
        // SAFETY: buf has room for `size2` bytes.
        let rc = unsafe {
            RegGetValueW(
                self.handle,
                PCWSTR::null(),
                PCWSTR(name_w.as_ptr()),
                RRF_RT_ANY | RRF_NOEXPAND,
                Some(&mut kind),
                Some(buf.as_mut_ptr().cast()),
                Some(&mut size2),
            )
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let chars = (size2 as usize / 2).min(buf.len());
        let end = buf[..chars].iter().position(|&c| c == 0).unwrap_or(chars);
        let raw = String::from_utf16_lossy(&buf[..end]);
        let value = if kind == REG_EXPAND_SZ {
            expand_env_vars(&raw)
        } else {
            raw
        };
        let trimmed = value.trim().to_string();
        (!trimmed.is_empty()).then_some(trimmed)
    }

    /// Reads a REG_DWORD value.
    pub fn get_dword(&self, name: &str) -> Option<u32> {
        let name_w = wide(name);
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        // SAFETY: `value` is a 4-byte writable buffer matching `size`.
        let rc = unsafe {
            RegGetValueW(
                self.handle,
                PCWSTR::null(),
                PCWSTR(name_w.as_ptr()),
                RRF_RT_REG_DWORD,
                None,
                Some((&raw mut value).cast()),
                Some(&mut size),
            )
        };
        (rc == ERROR_SUCCESS).then_some(value)
    }

    /// Reads a REG_QWORD value.
    pub fn get_qword(&self, name: &str) -> Option<u64> {
        let name_w = wide(name);
        let mut value: u64 = 0;
        let mut size = std::mem::size_of::<u64>() as u32;
        // SAFETY: `value` is an 8-byte writable buffer matching `size`.
        let rc = unsafe {
            RegGetValueW(
                self.handle,
                PCWSTR::null(),
                PCWSTR(name_w.as_ptr()),
                RRF_RT_REG_QWORD,
                None,
                Some((&raw mut value).cast()),
                Some(&mut size),
            )
        };
        (rc == ERROR_SUCCESS).then_some(value)
    }

    /// Last-write timestamp of this registry key as Unix milliseconds (if sane).
    pub fn last_write_time_ms(&self) -> Option<i64> {
        let mut ft = FILETIME::default();
        // SAFETY: only `lpftlastwritetime` is requested; the rest are None.
        let rc = unsafe {
            RegQueryInfoKeyW(
                self.handle,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(&mut ft),
            )
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let raw = (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime);
        filetime_to_unix_ms(raw)
    }

    /// All string values (`REG_SZ` / `REG_EXPAND_SZ`) of this key as `(name, value)`.
    /// Environment variables in `REG_EXPAND_SZ` values are expanded.
    pub fn string_values(&self) -> Vec<(String, String)> {
        let mut max_name: u32 = 0;
        let mut max_data: u32 = 0;
        // SAFETY: only the two out-params we need are passed; the rest are None.
        let rc = unsafe {
            RegQueryInfoKeyW(
                self.handle,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(&mut max_name),
                Some(&mut max_data),
                None,
                None,
            )
        };
        if rc != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut name_buf = vec![0u16; max_name as usize + 2];
        let mut data_buf = vec![0u8; max_data as usize + 4];
        let mut out = Vec::new();
        let mut index = 0u32;
        loop {
            let mut name_len = name_buf.len() as u32;
            let mut data_len = data_buf.len() as u32;
            let mut kind: u32 = 0;
            // SAFETY: both buffers are writable and sized as reported by RegQueryInfoKeyW.
            let rc = unsafe {
                RegEnumValueW(
                    self.handle,
                    index,
                    Some(PWSTR(name_buf.as_mut_ptr())),
                    &mut name_len,
                    None,
                    Some(&mut kind),
                    Some(data_buf.as_mut_ptr()),
                    Some(&mut data_len),
                )
            };
            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            if rc == ERROR_SUCCESS {
                let reg_kind = REG_VALUE_TYPE(kind);
                if reg_kind == REG_SZ || reg_kind == REG_EXPAND_SZ {
                    let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                    let byte_len = (data_len as usize).min(data_buf.len());
                    let u16s: Vec<u16> = data_buf[..byte_len]
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect();
                    let end = u16s.iter().position(|&c| c == 0).unwrap_or(u16s.len());
                    let raw = String::from_utf16_lossy(&u16s[..end]);
                    let value = if reg_kind == REG_EXPAND_SZ {
                        expand_env_vars(&raw)
                    } else {
                        raw
                    };
                    let trimmed = value.trim().to_string();
                    if !trimmed.is_empty() {
                        out.push((name, trimmed));
                    }
                }
            } else if rc != ERROR_MORE_DATA {
                break;
            }
            index += 1;
            if index > 100_000 {
                break;
            }
        }
        out
    }

    /// All values of this key as (name, raw bytes). Used for binary usage data.
    pub fn values(&self) -> Vec<(String, Vec<u8>)> {
        let mut max_name: u32 = 0;
        let mut max_data: u32 = 0;
        // SAFETY: only the two out-params we need are passed; the rest are None.
        let rc = unsafe {
            RegQueryInfoKeyW(
                self.handle,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(&mut max_name),
                Some(&mut max_data),
                None,
                None,
            )
        };
        if rc != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut name_buf = vec![0u16; max_name as usize + 2];
        let mut data_buf = vec![0u8; max_data as usize + 2];
        let mut out = Vec::new();
        let mut index = 0u32;
        loop {
            let mut name_len = name_buf.len() as u32;
            let mut data_len = data_buf.len() as u32;
            // SAFETY: both buffers are writable and sized as reported by RegQueryInfoKeyW.
            let rc = unsafe {
                RegEnumValueW(
                    self.handle,
                    index,
                    Some(PWSTR(name_buf.as_mut_ptr())),
                    &mut name_len,
                    None,
                    None,
                    Some(data_buf.as_mut_ptr()),
                    Some(&mut data_len),
                )
            };
            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            if rc == ERROR_SUCCESS {
                let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                let data = data_buf[..(data_len as usize).min(data_buf.len())].to_vec();
                out.push((name, data));
            } else if rc != ERROR_MORE_DATA {
                break;
            }
            index += 1;
            if index > 100_000 {
                break;
            }
        }
        out
    }
}

impl Drop for RegKey {
    fn drop(&mut self) {
        // SAFETY: handle was opened by RegOpenKeyExW and is closed exactly once.
        let _ = unsafe { RegCloseKey(self.handle) };
    }
}

/// Converts a Windows FILETIME (100 ns since 1601) into ms since 1970 (2000..2100 only).
pub fn filetime_to_unix_ms(ft: u64) -> Option<i64> {
    const EPOCH_DIFF_MS: i64 = 11_644_473_600_000;
    if ft == 0 {
        return None;
    }
    let ms = i64::try_from(ft / 10_000).ok()? - EPOCH_DIFF_MS;
    (946_684_800_000..4_102_444_800_000)
        .contains(&ms)
        .then_some(ms)
}

/// Expands `%NAME%` environment variables (unknown names are left as-is).
pub fn expand_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(val) if !name.is_empty() => out.push_str(&val),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expand_env_vars() {
        std::env::set_var("SPACEWISE_TEST_VAR", r"C:\X");
        assert_eq!(
            expand_env_vars(r"%SPACEWISE_TEST_VAR%\app.exe"),
            r"C:\X\app.exe"
        );
        assert_eq!(expand_env_vars("%NOPE_NOT_SET_123%"), "%NOPE_NOT_SET_123%");
        assert_eq!(expand_env_vars("100% sure"), "100% sure");
    }

    #[test]
    fn test_read_only_registry_open() {
        // Read-only: this key always exists on Windows.
        let key = RegKey::open(
            Hive::LocalMachine64,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion",
        );
        assert!(key.is_some());
        let key = key.expect("key");
        assert!(key.get_string("ProgramFilesDir").is_some());
        assert!(
            RegKey::open(Hive::CurrentUser, r"Software\SpaceWise-does-not-exist-xyz").is_none()
        );
    }

    #[test]
    fn test_last_write_time_and_string_values() {
        let key = RegKey::open(
            Hive::LocalMachine64,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion",
        )
        .expect("current version key");
        assert!(key.last_write_time_ms().is_some());
        let values = key.string_values();
        assert!(!values.is_empty());
        assert!(values
            .iter()
            .any(|(name, val)| name.eq_ignore_ascii_case("ProgramFilesDir") && !val.is_empty()));
    }
}
