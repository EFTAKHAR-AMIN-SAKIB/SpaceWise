use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use jwalk::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::error::AppError;
use crate::sandbox::default_sandbox_root;
use crate::scanner::tree::ScanResult;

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

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let zip_path = base_dir.join(format!("spacewise-backup-{ts}.zip"));

    let out_file = File::create(&zip_path)?;
    let mut writer = ZipWriter::new(out_file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    for &item_id in item_ids {
        let Some(src_path) = scan.resolve_item_path(item_id) else {
            continue;
        };
        if !src_path.exists() {
            continue;
        }

        let root_name = src_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("item-{item_id}"));

        if src_path.is_file() {
            add_file_to_zip(&mut writer, &src_path, &root_name, options)?;
        } else if src_path.is_dir() {
            for entry in WalkDir::new(&src_path).follow_links(false).into_iter().flatten() {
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
                    add_file_to_zip(&mut writer, &entry_path, &archive_name, options)?;
                }
            }
        }
    }

    writer
        .finish()
        .map_err(|e| AppError::Internal(format!("Failed to finalize backup zip: {e}")))?;

    Ok(zip_path.to_string_lossy().to_string())
}

fn add_file_to_zip(
    writer: &mut ZipWriter<File>,
    src: &Path,
    archive_name: &str,
    options: SimpleFileOptions,
) -> Result<(), AppError> {
    writer
        .start_file(archive_name, options)
        .map_err(|e| AppError::Internal(format!("Zip start_file error: {e}")))?;
    let mut f = File::open(src)?;
    std::io::copy(&mut f, writer)?;
    Ok(())
}
