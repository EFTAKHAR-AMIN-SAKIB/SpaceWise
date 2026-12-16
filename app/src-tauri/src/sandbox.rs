use std::fs::{self, File};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::error::AppError;

pub fn is_sandbox_mode() -> bool {
    std::env::var("SPACEWISE_SANDBOX").as_deref() == Ok("1") || cfg!(debug_assertions)
}

pub fn default_sandbox_root() -> PathBuf {
    std::env::temp_dir().join("spacewise-sandbox")
}

pub fn lexical_normalize(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let mut stack: Vec<Component<'_>> = Vec::new();
    for comp in Path::new(stripped).components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(stack.last(), Some(Component::Normal(_))) {
                    stack.pop();
                }
            }
            c => stack.push(c),
        }
    }
    let mut out = PathBuf::new();
    for c in stack {
        out.push(c.as_os_str());
    }
    out
}

pub fn is_inside_sandbox(path: &Path, sandbox_root: &Path) -> bool {
    let norm_path = lexical_normalize(path)
        .to_string_lossy()
        .to_lowercase()
        .trim_end_matches('\\')
        .to_string();
    let norm_root = lexical_normalize(sandbox_root)
        .to_string_lossy()
        .to_lowercase()
        .trim_end_matches('\\')
        .to_string();

    if norm_root.is_empty() {
        return false;
    }
    norm_path == norm_root || norm_path.starts_with(&format!(r"{norm_root}\"))
}

fn write_file_bytes(path: &Path, bytes: &[u8], age_days: Option<u64>) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)?;
    if let Some(days) = age_days {
        let target_time = SystemTime::now()
            .checked_sub(Duration::from_secs(days * 86_400))
            .unwrap_or_else(SystemTime::now);
        let file = File::options().write(true).open(path)?;
        file.set_modified(target_time)?;
    }
    Ok(())
}

/// Builds a deterministic SpaceWise test fixture tree inside `root` (must be under sandbox/temp).
pub fn build_sandbox_fixture(root: &Path) -> Result<(), AppError> {
    let profile = root.join("FakeProfile");
    let win = root.join("FakeWindows");

    // Temp junk (older than 1 day -> Safe; fresh -> Review/ignored by min_age)
    write_file_bytes(
        &profile.join(r"AppData\Local\Temp\old_junk.tmp"),
        &vec![0xAA; 16_384],
        Some(3),
    )?;
    write_file_bytes(
        &profile.join(r"AppData\Local\Temp\fresh.tmp"),
        &vec![0xBB; 1_050_000],
        None,
    )?;

    // Chrome Cache (Safe via overrides_ancestor) vs Profile files (NotRecommended)
    write_file_bytes(
        &profile.join(r"AppData\Local\Google\Chrome\User Data\Default\Cache\f_001"),
        &vec![0x11; 32_768],
        None,
    )?;
    write_file_bytes(
        &profile.join(r"AppData\Local\Google\Chrome\User Data\Default\Login Data"),
        b"sqlite-fake-logins",
        None,
    )?;
    write_file_bytes(
        &profile.join(r"AppData\Local\Google\Chrome\User Data\Default\Bookmarks"),
        b"{}",
        None,
    )?;

    // Electron app caches vs user config
    write_file_bytes(
        &profile.join(r"AppData\Roaming\FakeApp\Cache\c1"),
        &vec![0x22; 8_192],
        None,
    )?;
    write_file_bytes(
        &profile.join(r"AppData\Roaming\FakeApp\User\settings.json"),
        b"{\"theme\":\"dark\"}",
        None,
    )?;

    // Antigravity: Cache (Safe), conversations/brain (NotRecommended), backup (Review)
    write_file_bytes(
        &profile.join(r"AppData\Roaming\Antigravity\Cache\c1"),
        &vec![0x33; 16_384],
        None,
    )?;
    write_file_bytes(
        &profile.join(r".gemini\antigravity\conversations\a.pb"),
        b"pb-data",
        None,
    )?;
    write_file_bytes(
        &profile.join(r".gemini\antigravity\brain\123\task.md"),
        b"# task",
        None,
    )?;
    write_file_bytes(
        &profile.join(r".gemini\antigravity-backup\old.json"),
        b"{}",
        None,
    )?;

    // Claude Code: settings (NotRecommended), projects transcripts (Review)
    write_file_bytes(&profile.join(r".claude\settings.json"), b"{}", None)?;
    write_file_bytes(
        &profile.join(r".claude\projects\p\s.jsonl"),
        b"{\"msg\":1}\n",
        None,
    )?;

    // Dev caches
    write_file_bytes(
        &profile.join(r"AppData\Local\npm-cache\_cacache\obj1"),
        &vec![0x44; 16_384],
        None,
    )?;
    write_file_bytes(
        &profile.join(r".cargo\registry\cache\crate.crate"),
        &vec![0x55; 16_384],
        None,
    )?;

    // Projects
    let web_app = profile.join(r"Projects\web-app");
    write_file_bytes(&web_app.join("package.json"), b"{\"name\":\"web-app\"}", None)?;
    write_file_bytes(&web_app.join(r"src\index.ts"), b"console.log(1);", None)?;
    write_file_bytes(&web_app.join(".gitignore"), b"node_modules\n.next\ndist\n", None)?;
    write_file_bytes(&web_app.join(".env"), b"SECRET=demo", None)?;
    write_file_bytes(
        &web_app.join(r"node_modules\pkg\index.js"),
        &vec![0x66; 32_768],
        None,
    )?;
    write_file_bytes(&web_app.join(r".next\cache\a"), &vec![0x77; 16_384], None)?;
    write_file_bytes(&web_app.join(r"dist\bundle.js"), &vec![0x88; 16_384], None)?;

    let old_api = profile.join(r"Projects\old-api");
    write_file_bytes(&old_api.join("package.json"), b"{\"name\":\"old-api\"}", Some(200))?;
    write_file_bytes(
        &old_api.join(r"node_modules\x\a.js"),
        &vec![0x99; 24_576],
        Some(200),
    )?;

    let rust_tool = profile.join(r"Projects\rust-tool");
    write_file_bytes(&rust_tool.join("Cargo.toml"), b"[package]\nname=\"rust-tool\"\n", None)?;
    write_file_bytes(&rust_tool.join(r"src\main.rs"), b"fn main() {}", None)?;
    write_file_bytes(
        &rust_tool.join(r"target\debug\app.exe"),
        &vec![0xAB; 32_768],
        None,
    )?;

    let py_ml = profile.join(r"Projects\py-ml");
    write_file_bytes(&py_ml.join("pyproject.toml"), b"[project]\nname=\"py-ml\"\n", None)?;
    write_file_bytes(&py_ml.join(r".venv\pyvenv.cfg"), b"home = C:\\Python", None)?;
    write_file_bytes(&py_ml.join(r".venv\lib\a.py"), &vec![0xBC; 12_288], None)?;
    write_file_bytes(&py_ml.join(r"__pycache__\m.pyc"), b"pyc", None)?;

    let dist_not_ignored = profile.join(r"Projects\dist-not-ignored");
    write_file_bytes(
        &dist_not_ignored.join("package.json"),
        b"{\"name\":\"dist-not-ignored\"}",
        None,
    )?;
    write_file_bytes(
        &dist_not_ignored.join(r"dist\important.js"),
        b"// hand-edited dist",
        None,
    )?;

    // Personal files + duplicate pair
    write_file_bytes(&profile.join(r"Downloads\setup.exe"), &vec![0xCD; 8_192], None)?;
    write_file_bytes(&profile.join(r"Downloads\big.iso"), &vec![0xDE; 16_384], None)?;
    write_file_bytes(&profile.join(r"Downloads\photos.zip"), &vec![0xEF; 8_192], None)?;
    write_file_bytes(
        &profile.join(r"Pictures\Screenshots\Screenshot 1.png"),
        &vec![0x12; 4_096],
        None,
    )?;
    write_file_bytes(&profile.join(r"Videos\clip.mp4"), &vec![0x34; 16_384], None)?;

    let dup_bytes = vec![0x5A; 1_100_000];
    write_file_bytes(&profile.join(r"Documents\a.pdf"), &dup_bytes, Some(10))?;
    write_file_bytes(&profile.join(r"Downloads\a (1).pdf"), &dup_bytes, Some(2))?;

    // Virtual disk
    write_file_bytes(
        &profile.join(r"AppData\Local\Docker\wsl\disk\docker_data.vhdx"),
        &vec![0x7E; 32_768],
        None,
    )?;

    // FakeWindows (Temp allowlisted Safe; System32 Locked by guard)
    write_file_bytes(&win.join(r"Temp\x.tmp"), &vec![0x2A; 8_192], Some(3))?;
    write_file_bytes(&win.join(r"System32\kernel32.dll"), b"MZ-fake-kernel32", None)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_mode_matches_build_profile_by_default() {
        // Without SPACEWISE_SANDBOX=1, debug builds run in sandbox mode and release builds do not.
        if std::env::var("SPACEWISE_SANDBOX").is_err() {
            assert_eq!(is_sandbox_mode(), cfg!(debug_assertions));
        }
    }
}
