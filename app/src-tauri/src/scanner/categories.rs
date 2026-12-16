use std::path::Path;

use crate::models::Category;

const IMAGE_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "heic", "heif", "raw", "cr2", "nef", "arw",
    "tiff", "tif", "svg",
];
const VIDEO_EXTS: &[&str] = &["mp4", "mkv", "mov", "avi", "wmv", "webm", "flv", "m4v", "ts"];
const AUDIO_EXTS: &[&str] = &["mp3", "wav", "flac", "aac", "ogg", "m4a", "wma", "opus"];
const DOC_EXTS: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "csv", "rtf", "odt",
];
const ARCHIVE_EXTS: &[&str] = &["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst", "tgz"];
const INSTALLER_EXTS: &[&str] = &["msi", "msix", "appx", "appxbundle", "msp"];
const DISK_IMAGE_EXTS: &[&str] = &["iso", "img", "dmg", "vhd"];
const VIRTUAL_DISK_EXTS: &[&str] = &["vhdx", "vmdk", "vdi", "qcow2"];

pub fn classify_category(path_lower: &str, name_lower: &str, is_dir: bool) -> Category {
    if is_dir {
        if path_lower.contains(r"\screenshots") {
            return Category::Screenshots;
        }
        if path_lower.contains(r"\downloads") {
            return Category::Downloads;
        }
        return Category::Other;
    }

    let ext = Path::new(name_lower)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    let is_image = IMAGE_EXTS.contains(&ext);
    if is_image
        && (path_lower.contains(r"\screenshots\")
            || name_lower.starts_with("screenshot")
            || name_lower.starts_with("screen shot")
            || name_lower.starts_with("snip")
            || name_lower.starts_with("capture_"))
    {
        return Category::Screenshots;
    }

    let in_downloads = path_lower.contains(r"\downloads\");
    if in_downloads {
        if ext == "exe" && looks_like_installer(name_lower) {
            return Category::Installers;
        }
        if INSTALLER_EXTS.contains(&ext) {
            return Category::Installers;
        }
        if ARCHIVE_EXTS.contains(&ext) {
            return Category::Archives;
        }
        if DISK_IMAGE_EXTS.contains(&ext) {
            return Category::DiskImages;
        }
        return Category::Downloads;
    }

    if VIDEO_EXTS.contains(&ext) {
        return Category::Videos;
    }
    if is_image {
        return Category::Photos;
    }
    if AUDIO_EXTS.contains(&ext) {
        return Category::Audio;
    }
    if DOC_EXTS.contains(&ext) {
        return Category::Documents;
    }
    if ARCHIVE_EXTS.contains(&ext) {
        return Category::Archives;
    }
    if INSTALLER_EXTS.contains(&ext) || (ext == "exe" && looks_like_installer(name_lower)) {
        return Category::Installers;
    }
    if DISK_IMAGE_EXTS.contains(&ext) {
        return Category::DiskImages;
    }
    if VIRTUAL_DISK_EXTS.contains(&ext) {
        return Category::VirtualDisks;
    }

    Category::Other
}

fn looks_like_installer(name_lower: &str) -> bool {
    name_lower.contains("setup")
        || name_lower.contains("install")
        || name_lower.contains("installer")
        || name_lower.contains("update")
        || name_lower.starts_with("rustup-init")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screenshot_detection() {
        assert_eq!(
            classify_category(
                r"c:\users\rahim\pictures\screenshots\img1.png",
                "img1.png",
                false
            ),
            Category::Screenshots
        );
        assert_eq!(
            classify_category(
                r"c:\users\rahim\desktop\screenshot 2026-12-16.png",
                "screenshot 2026-12-16.png",
                false
            ),
            Category::Screenshots
        );
    }

    #[test]
    fn test_downloads_subcategories() {
        assert_eq!(
            classify_category(
                r"c:\users\rahim\downloads\node-setup.exe",
                "node-setup.exe",
                false
            ),
            Category::Installers
        );
        assert_eq!(
            classify_category(
                r"c:\users\rahim\downloads\archive.zip",
                "archive.zip",
                false
            ),
            Category::Archives
        );
        assert_eq!(
            classify_category(r"c:\users\rahim\downloads\notes.pdf", "notes.pdf", false),
            Category::Downloads
        );
    }
}
