//! Reads each installed app's own icon so the Apps list can show real logos.
//!
//! Read-only: Windows loads the icon resource from the app's `.exe` / `.dll` / `.ico` as data
//! (nothing is executed). Source: the registry `DisplayIcon` value, else the app's main exe in its
//! install folder (only when the name matches the app or it is the only exe there). Any failure
//! simply means "no icon" — the UI then shows the letter avatar.

use std::path::{Path, PathBuf};

use windows::core::HSTRING;
use windows::Win32::Foundation::S_OK;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
use windows::Win32::UI::Shell::SHDefExtractIconW;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

use crate::apps::classify::normalize_token;
use crate::apps::leftovers::record_tokens;
use crate::apps::model::AppRecord;
use crate::apps::png::{base64, encode_rgba};

/// Icon edge in pixels (shown at ~36 CSS px; 48 stays sharp at 125–150 % scaling).
pub const ICON_PX: u32 = 48;

/// Parses a `DisplayIcon` value: `"C:\x\app.exe",0`, `C:\x\app.exe,-101`, `C:\x\app.ico`.
pub fn parse_icon_location(value: &str) -> Option<(PathBuf, i32)> {
    let s = value.trim();
    let (path, index) = if let Some(rest) = s.strip_prefix('"') {
        let end = rest.find('"')?;
        let tail = rest[end + 1..].trim().trim_start_matches(',').trim();
        (&rest[..end], tail.parse().unwrap_or(0))
    } else {
        match s.rsplit_once(',') {
            Some((p, i)) if i.trim().parse::<i32>().is_ok() => (p, i.trim().parse().unwrap_or(0)),
            _ => (s, 0),
        }
    };
    let path = path.trim().trim_matches('"');
    // Never touch network paths (they can hang); only real icon containers.
    if path.is_empty() || path.starts_with(r"\\") {
        return None;
    }
    let lower = path.to_lowercase();
    let ok = [".exe", ".ico", ".dll"].iter().any(|e| lower.ends_with(e));
    ok.then(|| (PathBuf::from(path), index))
}

pub(crate) fn is_helper_exe(stem: &str) -> bool {
    const HELPERS: &[&str] = &[
        "unins", "uninst", "update", "crash", "helper", "setup", "install", "elevat", "notif",
        "report", "service", "updater",
    ];
    HELPERS.iter().any(|h| stem.contains(h))
}

/// The app's main exe in its install folder (or its `bin` folder): name matches the app, or it
/// is the only exe there.
pub(crate) fn exe_in_install_dir(app: &AppRecord) -> Option<PathBuf> {
    let dir = app.install_dir.as_ref()?;
    main_exe_in(dir, app).or_else(|| main_exe_in(&dir.join("bin"), app))
}

fn main_exe_in(dir: &Path, app: &AppRecord) -> Option<PathBuf> {
    let mut exes: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let p = e.path();
            let ext = p.extension()?.to_string_lossy().to_lowercase();
            let stem = p.file_stem()?.to_string_lossy().to_lowercase();
            (ext == "exe" && !is_helper_exe(&stem)).then_some((stem, p))
        })
        .collect();
    exes.sort();
    let tokens = record_tokens(app);
    exes.iter()
        .find(|(stem, _)| tokens.contains(&normalize_token(stem)))
        .or_else(|| (exes.len() == 1).then(|| &exes[0]))
        .map(|(_, p)| p.clone())
}

/// Where to read this app's icon from, if anywhere.
pub fn icon_source(app: &AppRecord) -> Option<(PathBuf, i32)> {
    app.display_icon
        .as_deref()
        .and_then(parse_icon_location)
        .filter(|(p, _)| p.is_file())
        .or_else(|| exe_in_install_dir(app).map(|p| (p, 0)))
}

/// `data:image/png;base64,…` for the icon at `path`/`index`, or None.
pub fn icon_data_url(path: &Path, index: i32) -> Option<String> {
    extract_icon_png(path, index, ICON_PX)
        .map(|png| format!("data:image/png;base64,{}", base64(&png)))
}

fn extract_icon_png(path: &Path, index: i32, size: u32) -> Option<Vec<u8>> {
    let wide = HSTRING::from(path.as_os_str());
    let mut hicon = HICON::default();
    // SAFETY: valid wide string; `hicon` receives an icon we destroy below.
    let hr = unsafe { SHDefExtractIconW(&wide, index, 0, Some(&mut hicon), None, size) };
    if hr != S_OK || hicon.is_invalid() {
        return None;
    }
    let pixels = hicon_to_rgba(hicon);
    // SAFETY: we own `hicon`.
    unsafe {
        let _ = DestroyIcon(hicon);
    }
    let (w, h, px) = pixels?;
    encode_rgba(w, h, &px)
}

fn gdi(h: HBITMAP) -> HGDIOBJ {
    HGDIOBJ(h.0)
}

fn bitmap_size(hbm: HBITMAP) -> Option<(u32, u32)> {
    let mut bm = BITMAP::default();
    // SAFETY: `bm` is a correctly sized BITMAP buffer.
    let n = unsafe {
        GetObjectW(
            gdi(hbm),
            std::mem::size_of::<BITMAP>() as i32,
            Some((&mut bm as *mut BITMAP).cast()),
        )
    };
    (n != 0).then(|| (bm.bmWidth.unsigned_abs(), bm.bmHeight.unsigned_abs()))
}

/// Top-down 32-bit BGRA pixels of a bitmap.
fn dib_32(hbm: HBITMAP, w: u32, h: u32) -> Option<Vec<u8>> {
    // SAFETY: memory DC created and deleted here.
    let hdc = unsafe { CreateCompatibleDC(None) };
    if hdc.is_invalid() {
        return None;
    }
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    // SAFETY: `buf` holds exactly w*h 32-bit pixels as described by `bmi`.
    let lines = unsafe {
        GetDIBits(
            hdc,
            hbm,
            0,
            h,
            Some(buf.as_mut_ptr().cast()),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    // SAFETY: created above.
    unsafe {
        let _ = DeleteDC(hdc);
    }
    (lines == h as i32).then_some(buf)
}

/// Straight-alpha RGBA pixels of an icon (alpha from the mask for old icons without alpha).
fn hicon_to_rgba(hicon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = ICONINFO::default();
    // SAFETY: `info` receives two bitmaps that we delete below.
    unsafe { GetIconInfo(hicon, &mut info) }.ok()?;
    let read = || -> Option<(u32, u32, Vec<u8>)> {
        if info.hbmColor.is_invalid() {
            return None; // monochrome icon — keep the letter avatar
        }
        let (w, h) = bitmap_size(info.hbmColor)?;
        if w == 0 || h == 0 || w > 256 || h > 256 {
            return None;
        }
        let mut px = dib_32(info.hbmColor, w, h)?;
        if px.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            let mask = dib_32(info.hbmMask, w, h)?;
            for (p, m) in px
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(mask.as_chunks::<4>().0)
            {
                p[3] = if m[0] != 0 { 0 } else { 255 };
            }
        }
        for p in px.as_chunks_mut::<4>().0 {
            p.swap(0, 2); // BGRA → RGBA
        }
        Some((w, h, px))
    };
    let out = read();
    // SAFETY: GetIconInfo gave us ownership of both bitmaps.
    unsafe {
        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(gdi(info.hbmColor));
        }
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(gdi(info.hbmMask));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_icon_location() {
        assert_eq!(
            parse_icon_location(r#""C:\Program Files\App\app.exe",0"#),
            Some((PathBuf::from(r"C:\Program Files\App\app.exe"), 0))
        );
        assert_eq!(
            parse_icon_location(r"C:\Program Files\App\app.exe,-101"),
            Some((PathBuf::from(r"C:\Program Files\App\app.exe"), -101))
        );
        assert_eq!(
            parse_icon_location(r"C:\Windows\Installer\{X}\icon.ico"),
            Some((PathBuf::from(r"C:\Windows\Installer\{X}\icon.ico"), 0))
        );
        assert_eq!(parse_icon_location(r"\\server\share\app.exe"), None);
        assert_eq!(parse_icon_location(r"C:\x\readme.txt"), None);
        assert_eq!(parse_icon_location(""), None);
    }

    #[test]
    fn test_helper_exes_are_skipped() {
        assert!(is_helper_exe("unins000"));
        assert!(is_helper_exe("update"));
        assert!(!is_helper_exe("code"));
    }

    /// Read-only: extracts the icon of Windows Explorer.
    #[test]
    fn test_extracts_a_real_icon() {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        let explorer = Path::new(&windir).join("explorer.exe");
        if !explorer.exists() {
            return;
        }
        let url = icon_data_url(&explorer, 0).expect("explorer icon");
        assert!(url.starts_with("data:image/png;base64,iVBORw0KGgo"));
    }
}
