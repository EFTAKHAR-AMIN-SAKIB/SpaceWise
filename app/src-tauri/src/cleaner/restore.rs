//! "Restore" on the History page: puts one cleaned item back where it was.

use std::path::{Path, PathBuf};

use trash::TrashItem;

use crate::error::AppError;
use crate::sandbox::{default_sandbox_root, is_inside_sandbox};

/// How far apart Windows' deletion time and our history time may be (one long clean-up run).
const MAX_TIME_GAP_MS: i64 = 6 * 3_600_000;

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// The Recycle Bin entry that belongs to a history row: same original path, closest in time.
fn find_entry(items: Vec<TrashItem>, original: &Path, cleaned_ms: i64) -> Option<TrashItem> {
    items
        .into_iter()
        .filter(|i| same_path(&i.original_path(), original))
        .map(|i| ((i.time_deleted * 1000 - cleaned_ms).abs(), i))
        .filter(|(gap, _)| *gap <= MAX_TIME_GAP_MS)
        .min_by_key(|(gap, _)| *gap)
        .map(|(_, i)| i)
}

/// Restores `original` from the Recycle Bin. Never overwrites something that exists now.
pub fn restore_from_bin(original: &str, cleaned_ms: i64, sandbox_mode: bool) -> Result<(), AppError> {
    let path = PathBuf::from(original);
    if sandbox_mode && !is_inside_sandbox(&path, &default_sandbox_root()) {
        return Err(AppError::InvalidInput("Blocked by Sandbox Mode.".into()));
    }
    if std::fs::symlink_metadata(&path).is_ok() {
        return Err(AppError::InvalidInput(
            "Something with this name already exists there, so nothing was restored.".into(),
        ));
    }
    let items = trash::os_limited::list()
        .map_err(|e| AppError::Internal(format!("Could not read the Recycle Bin ({e}).")))?;
    let Some(entry) = find_entry(items, &path, cleaned_ms) else {
        return Err(AppError::InvalidInput(
            "This item is no longer in the Recycle Bin.".into(),
        ));
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    trash::os_limited::restore_all([entry])
        .map_err(|e| AppError::Internal(format!("Windows could not restore this item ({e}).")))?;
    if std::fs::symlink_metadata(&path).is_err() {
        return Err(AppError::Internal(
            "Windows did not restore this item. Open the Recycle Bin to restore it by hand.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn now_ms() -> i64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
    }

    #[test]
    fn test_recycle_then_restore_round_trip() {
        let dir = default_sandbox_root().join(format!("restore-test-{}", std::process::id()));
        let folder = dir.join("Old stuff");
        fs::create_dir_all(&folder).expect("mkdir");
        fs::write(folder.join("note.txt"), "keep me").expect("write");
        let original = folder.to_string_lossy().to_string();

        trash::delete(&folder).expect("recycle");
        assert!(!folder.exists());
        // Wrong time → not "this" clean-up.
        assert!(restore_from_bin(&original, now_ms() - 90 * 86_400_000, true).is_err());

        // Occupied target → refuse, never overwrite.
        fs::create_dir_all(&folder).expect("mkdir");
        assert!(restore_from_bin(&original, now_ms(), true).is_err());
        fs::remove_dir(&folder).expect("remove empty dir");

        restore_from_bin(&original, now_ms(), true).expect("restore");
        assert_eq!(fs::read_to_string(folder.join("note.txt")).expect("read"), "keep me");
        assert!(restore_from_bin(&original, now_ms(), true).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_sandbox_mode_refuses_real_paths() {
        assert!(restore_from_bin(r"C:\Users\someone\file.txt", now_ms(), true).is_err());
    }
}
