//! Offline Authenticode digital signature verification for installed apps.
//!
//! Strictly read-only and offline: uses `WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE`
//! and `WTD_REVOKE_NONE` so Windows never makes any network call when checking a signature.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, TRUST_E_NOSIGNATURE};
use windows::Win32::Security::Cryptography::{
    CertCloseStore, CertFindCertificateInStore, CertFreeCertificateContext, CertGetNameStringW,
    CryptMsgClose, CryptMsgGetParam, CryptQueryObject, CERT_FIND_SUBJECT_CERT,
    CERT_INFO, CERT_NAME_SIMPLE_DISPLAY_TYPE, CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
    CERT_QUERY_FORMAT_FLAG_BINARY, CERT_QUERY_OBJECT_FILE, CMSG_SIGNER_INFO,
    CMSG_SIGNER_INFO_PARAM, HCERTSTORE, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
};
use windows::Win32::Security::WinTrust::{
    WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
    WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE,
    WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
    WTD_UI_NONE,
};

use crate::apps::icons::{exe_in_install_dir, is_helper_exe, parse_icon_location};
use crate::apps::model::{AppRecord, SignatureStatus};
use crate::apps::uninstall::parse_command_line;
use crate::apps::usage::is_inside;
use crate::rules::paths::normalize_path;

// Trust errors indicating no embedded signature (as opposed to a tampered/invalid signature).
const TRUST_E_SUBJECT_FORM_UNKNOWN: i32 = 0x800B_0003u32 as i32;
const TRUST_E_PROVIDER_UNKNOWN: i32 = 0x800B_0001u32 as i32;

// The only results that really mean "something is wrong with this file".
const TRUST_E_BAD_DIGEST: i32 = 0x8009_6010u32 as i32;
const CERT_E_REVOKED: i32 = 0x800B_010Cu32 as i32;
const TRUST_E_EXPLICIT_DISTRUST: i32 = 0x800B_0111u32 as i32;

/// Maps a `WinVerifyTrust` result. We check offline, so an incomplete certificate chain, an
/// unknown root or an expired certificate only means "couldn't confirm", never "tampered".
pub(crate) fn status_from_code(code: i32) -> SignatureStatus {
    match code {
        c if c == ERROR_SUCCESS.0 as i32 => SignatureStatus::Verified,
        c if c == TRUST_E_NOSIGNATURE.0
            || c == TRUST_E_SUBJECT_FORM_UNKNOWN
            || c == TRUST_E_PROVIDER_UNKNOWN =>
        {
            SignatureStatus::Unsigned
        }
        TRUST_E_BAD_DIGEST | CERT_E_REVOKED | TRUST_E_EXPLICIT_DISTRUST => SignatureStatus::Invalid,
        _ => SignatureStatus::Unknown,
    }
}

/// The program file that represents an app, and whether it is the app's MAIN program
/// (`false` = only an updater / setup / uninstaller could be found).
pub fn main_exe_for_app(app: &AppRecord, windir_norm: &str) -> Option<(PathBuf, bool)> {
    let is_helper = |p: &Path| {
        p.file_stem()
            .is_none_or(|s| is_helper_exe(&s.to_string_lossy().to_lowercase()))
    };
    // Icon files in C:\Windows\Installer are icon stubs made by Windows, not the program.
    let icon_exe = app
        .display_icon
        .as_deref()
        .and_then(parse_icon_location)
        .map(|(p, _)| p)
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")))
        .filter(|p| p.is_file() && !is_inside(&normalize_path(p), windir_norm));
    if let Some(p) = icon_exe.as_ref().filter(|p| !is_helper(p)) {
        return Some((p.clone(), true));
    }
    if let Some(exe) = exe_in_install_dir(app).filter(|e| e.is_file()) {
        return Some((exe, true));
    }
    if let Some(p) = icon_exe {
        return Some((p, false));
    }
    if let (Some(cmd), Some(install_dir)) =
        (app.uninstall_cmd.as_deref(), app.install_dir.as_deref())
    {
        if let Some((exe, _)) = parse_command_line(cmd) {
            if exe.is_file() && is_inside(&normalize_path(&exe), &normalize_path(install_dir)) {
                return Some((exe, false));
            }
        }
    }
    None
}

/// Checks an executable's Authenticode signature offline and extracts the signer display name.
pub fn verify_exe_signature(path: &Path) -> (SignatureStatus, Option<String>) {
    if !path.is_file() {
        return (SignatureStatus::Unknown, None);
    }

    let wide = HSTRING::from(path.as_os_str());
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: std::ptr::null_mut(),
    };

    let mut data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        // Strictly offline: never touch the network for CRL/OCSP/AIA lookups.
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };

    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: `action` and `data` live for the duration of the call; `file_info` and `wide` outlive it.
    let status_code = unsafe {
        WinVerifyTrust(
            windows::Win32::Foundation::HWND::default(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast::<c_void>(),
        )
    };

    // Always close the WinVerifyTrust state handle.
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: matches the verify call above to release `hWVTStateData`.
    let _ = unsafe {
        WinVerifyTrust(
            windows::Win32::Foundation::HWND::default(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast::<c_void>(),
        )
    };

    let status = status_from_code(status_code);
    let signer = if status == SignatureStatus::Unsigned {
        None
    } else {
        read_signer_display_name(path)
    };

    (status, signer)
}

/// Best-effort read of the embedded Authenticode signer's simple display name.
fn read_signer_display_name(path: &Path) -> Option<String> {
    let wide = HSTRING::from(path.as_os_str());
    let mut store = HCERTSTORE::default();
    let mut msg: *mut c_void = std::ptr::null_mut();

    // SAFETY: queries embedded PKCS#7 signature metadata read-only; handles are closed below.
    let ok = unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            wide.as_ptr().cast::<c_void>(),
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            None,
            None,
            None,
            Some(&mut store),
            Some(&mut msg),
            None,
        )
    };
    if ok.is_err() || store.is_invalid() || msg.is_null() {
        unsafe {
            if !msg.is_null() {
                let _ = CryptMsgClose(Some(msg));
            }
            if !store.is_invalid() {
                let _ = CertCloseStore(Some(store), 0);
            }
        }
        return None;
    }

    let name = extract_signer_from_msg_and_store(msg, store);

    // SAFETY: both handles were created by CryptQueryObject above.
    unsafe {
        let _ = CryptMsgClose(Some(msg));
        let _ = CertCloseStore(Some(store), 0);
    }
    name
}

fn extract_signer_from_msg_and_store(msg: *mut c_void, store: HCERTSTORE) -> Option<String> {
    let mut signer_info_size: u32 = 0;
    // SAFETY: first call queries the required buffer size for CMSG_SIGNER_INFO.
    let ok_sz = unsafe {
        CryptMsgGetParam(
            msg,
            CMSG_SIGNER_INFO_PARAM,
            0,
            None,
            &mut signer_info_size,
        )
    };
    if ok_sz.is_err() || signer_info_size < std::mem::size_of::<CMSG_SIGNER_INFO>() as u32 {
        return None;
    }

    let mut buf = vec![0u8; signer_info_size as usize];
    // SAFETY: `buf` is sized exactly to `signer_info_size`.
    let ok_info = unsafe {
        CryptMsgGetParam(
            msg,
            CMSG_SIGNER_INFO_PARAM,
            0,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            &mut signer_info_size,
        )
    };
    if ok_info.is_err() {
        return None;
    }

    // SAFETY: `buf` holds a valid CMSG_SIGNER_INFO populated by CryptMsgGetParam.
    let signer_info = unsafe { &*(buf.as_ptr().cast::<CMSG_SIGNER_INFO>()) };
    let cert_info = CERT_INFO {
        Issuer: signer_info.Issuer,
        SerialNumber: signer_info.SerialNumber,
        ..Default::default()
    };

    let encoding = X509_ASN_ENCODING | PKCS_7_ASN_ENCODING;
    // SAFETY: `cert_info` borrows issuer/serial from `buf`, which stays alive for this call.
    let cert_ctx = unsafe {
        CertFindCertificateInStore(
            store,
            encoding,
            0,
            CERT_FIND_SUBJECT_CERT,
            Some((&cert_info as *const CERT_INFO).cast::<c_void>()),
            None,
        )
    };
    if cert_ctx.is_null() {
        return None;
    }

    // SAFETY: first call gets the length (including NUL terminator).
    let needed = unsafe {
        CertGetNameStringW(
            cert_ctx,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            None,
            None,
        )
    };
    let result = if needed > 1 {
        let mut name_buf = vec![0u16; needed as usize];
        // SAFETY: `name_buf` holds `needed` UTF-16 code units.
        let written = unsafe {
            CertGetNameStringW(
                cert_ctx,
                CERT_NAME_SIMPLE_DISPLAY_TYPE,
                0,
                None,
                Some(&mut name_buf),
            )
        };
        if written > 1 {
            let end = (written as usize - 1).min(name_buf.len());
            let s = String::from_utf16_lossy(&name_buf[..end]).trim().to_string();
            (!s.is_empty()).then_some(s)
        } else {
            None
        }
    } else {
        None
    };

    // SAFETY: `cert_ctx` was returned by CertFindCertificateInStore and must be freed once.
    unsafe {
        let _ = CertFreeCertificateContext(Some(cert_ctx));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sandbox::default_sandbox_root;

    #[test]
    fn test_offline_doubts_are_not_reported_as_tampering() {
        assert_eq!(status_from_code(0), SignatureStatus::Verified);
        assert_eq!(status_from_code(TRUST_E_NOSIGNATURE.0), SignatureStatus::Unsigned);
        assert_eq!(status_from_code(TRUST_E_BAD_DIGEST), SignatureStatus::Invalid);
        // CERT_E_EXPIRED, CERT_E_UNTRUSTEDROOT, CERT_E_CHAINING
        for code in [0x800B_0101u32, 0x800B_0109, 0x800B_010A] {
            assert_eq!(status_from_code(code as i32), SignatureStatus::Unknown);
        }
    }

    #[test]
    fn test_missing_file_returns_unknown() {
        let (status, signer) = verify_exe_signature(Path::new(r"C:\spacewise-missing-file.exe"));
        assert_eq!(status, SignatureStatus::Unknown);
        assert!(signer.is_none());
    }

    #[test]
    fn test_unsigned_dummy_file_returns_unsigned() {
        let dir = default_sandbox_root().join("sig-test");
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("dummy.exe");
        std::fs::write(&file, b"not a signed executable").expect("write dummy");
        let (status, signer) = verify_exe_signature(&file);
        assert_eq!(status, SignatureStatus::Unsigned);
        assert!(signer.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_explorer_signature_offline_does_not_panic() {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        let explorer = Path::new(&windir).join("explorer.exe");
        if !explorer.exists() {
            return;
        }
        // On Windows, system binaries may be catalog-signed rather than embedded-signed;
        // verify_exe_signature must never panic and returns a valid status.
        let (status, _signer) = verify_exe_signature(&explorer);
        assert!(matches!(
            status,
            SignatureStatus::Verified | SignatureStatus::Unsigned | SignatureStatus::Invalid
        ));
    }
}
