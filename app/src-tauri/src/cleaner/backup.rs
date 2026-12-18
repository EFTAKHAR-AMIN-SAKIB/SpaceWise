use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use jwalk::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::error::AppError;
use crate::sandbox::default_sandbox_root;
use crate::scanner::tree::ScanResult;

/// Name of the note added to the archive when some files could not be read.
const SKIPPED_NOTE_NAME: &str = "SPACEWISE-SKIPPED-FILES.txt";

fn safe_archive_component(raw: &str) -> String {
    raw.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c => c,
        })
        .collect()
}

/// Picks `<base>/spacewise-backup-<ms>[-n].zip` that does not exist yet (nor its `.partial`).
fn pick_zip_paths(base_dir: &Path) -> (PathBuf, PathBuf) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut n: u32 = 0;
    loop {
        let stem = if n == 0 {
            format!("spacewise-backup-{ts}")
        } else {
            format!("spacewise-backup-{ts}-{n}")
        };
        let final_path = base_dir.join(format!("{stem}.zip"));
        let partial_path = base_dir.join(format!("{stem}.zip.partial"));
        if !final_path.exists() && !partial_path.exists() {
            return (final_path, partial_path);
        }
        n += 1;
    }
}

pub fn create_backup_zip(
    scan: &ScanResult,
    item_ids: &[u64],
    dest_folder: Option<&str>,
    sandbox_mode: bool,
) -> Result<String, AppError> {
    if item_ids.is_empty() {
        return Err(AppError::InvalidInput("No items provided for backup".to_string()));
    }

    let base_dir: PathBuf = match dest_folder.map(str::trim).filter(|s| !s.is_empty()) {
        Some(custom) => PathBuf::from(custom),
        None if sandbox_mode => default_sandbox_root().join("backups"),
        None => std::env::var("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir())
            .join("Desktop")
            .join("SpaceWise-Backups"),
    };

    fs::create_dir_all(&base_dir)?;

    let (zip_path, partial_path) = pick_zip_paths(&base_dir);
    let out_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial_path)?;

    match write_archive(scan, item_ids, out_file) {
        Ok(()) => {
            if let Err(e) = fs::rename(&partial_path, &zip_path) {
                let _ = fs::remove_file(&partial_path);
                return Err(AppError::Io(e));
            }
            Ok(zip_path.to_string_lossy().to_string())
        }
        Err(e) => {
            let _ = fs::remove_file(&partial_path);
            Err(e)
        }
    }
}

fn write_archive(scan: &ScanResult, item_ids: &[u64], out_file: File) -> Result<(), AppError> {
    let mut writer = ZipWriter::new(out_file);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);

    let mut added: u64 = 0;
    let mut skipped: Vec<String> = Vec::new();

    for &item_id in item_ids {
        let Some(src_path) = scan.resolve_item_path(item_id) else {
            skipped.push(format!("item #{item_id}: not found in the current scan"));
            continue;
        };
        if !src_path.exists() {
            skipped.push(format!("{}: no longer exists", src_path.display()));
            continue;
        }

        let name = src_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "item".to_string());
        // Prefix with the item id so two selected items with the same name never collide.
        let root_name = safe_archive_component(&format!("{item_id}-{name}"));

        if src_path.is_file() {
            if add_file_to_zip(&mut writer, &src_path, &root_name, options, &mut skipped)? {
                added += 1;
            }
        } else if src_path.is_dir() {
            for entry_res in WalkDir::new(&src_path).follow_links(false) {
                let entry = match entry_res {
                    Ok(e) => e,
                    Err(e) => {
                        skipped.push(format!("{}: could not be listed ({e})", src_path.display()));
                        continue;
                    }
                };
                if !entry.file_type.is_file() {
                    continue;
                }
                let entry_path = entry.path();
                if let Ok(rel) = entry_path.strip_prefix(&src_path) {
                    let archive_name = format!(
                        "{}/{}",
                        root_name,
                        rel.to_string_lossy().replace('\\', "/")
                    );
                    if add_file_to_zip(&mut writer, &entry_path, &archive_name, options, &mut skipped)?
                    {
                        added += 1;
                    }
                }
            }
        }
    }

    if added == 0 {
        return Err(AppError::InvalidInput(
            "Nothing could be backed up — the selected files are missing, locked, or unreadable."
                .to_string(),
        ));
    }

    if !skipped.is_empty() {
        writer
            .start_file(SKIPPED_NOTE_NAME, options)
            .map_err(|e| AppError::Internal(format!("Zip start_file error: {e}")))?;
        let mut note = String::from(
            "SpaceWise could not read these files (in use, locked, or access denied).\r\n\
             They are NOT inside this backup:\r\n\r\n",
        );
        for s in &skipped {
            note.push_str(s);
            note.push_str("\r\n");
        }
        writer.write_all(note.as_bytes())?;
        tracing::warn!("Backup skipped {} unreadable file(s)", skipped.len());
    }

    let mut inner = writer
        .finish()
        .map_err(|e| AppError::Internal(format!("Failed to finalize backup zip: {e}")))?;
    inner.flush()?;
    inner.sync_all()?;
    Ok(())
}

/// Adds one file. Unreadable/locked files are recorded in `skipped` instead of aborting the backup.
/// Returns Ok(true) when the file was added. Errors only for archive-level (write) failures.
fn add_file_to_zip(
    writer: &mut ZipWriter<File>,
    src: &Path,
    archive_name: &str,
    options: SimpleFileOptions,
    skipped: &mut Vec<String>,
) -> Result<bool, AppError> {
    let mut f = match File::open(src) {
        Ok(f) => f,
        Err(e) => {
            skipped.push(format!("{}: {e}", src.display()));
            return Ok(false);
        }
    };
    writer
        .start_file(archive_name, options)
        .map_err(|e| AppError::Internal(format!("Zip start_file error: {e}")))?;
    if let Err(e) = std::io::copy(&mut f, writer) {
        // Drop the half-written entry so the archive stays valid.
        writer
            .abort_file()
            .map_err(|ze| AppError::Internal(format!("Zip abort_file error: {ze}")))?;
        skipped.push(format!("{}: {e}", src.display()));
        return Ok(false);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archive_component_sanitized() {
        assert_eq!(safe_archive_component("12-a:b*c"), "12-a_b_c");
    }

    #[test]
    fn test_pick_zip_paths_unique() {
        let dir = default_sandbox_root().join("backup-names-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let (a, ap) = pick_zip_paths(&dir);
        assert!(ap.to_string_lossy().ends_with(".zip.partial"));
        fs::write(&a, b"x").expect("write");
        let (b, _) = pick_zip_paths(&dir);
        assert_ne!(a, b);
        let _ = fs::remove_dir_all(&dir);
    }
}
