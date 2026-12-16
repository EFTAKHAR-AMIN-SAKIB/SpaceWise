use std::collections::BTreeMap;

use sysinfo::{DiskKind, Disks};

use crate::error::AppError;
use crate::models::DriveInfo;

pub fn collect_drives() -> Vec<DriveInfo> {
    let disks = Disks::new_with_refreshed_list();
    let mut by_letter: BTreeMap<String, DriveInfo> = BTreeMap::new();

    for disk in &disks {
        let mount = disk.mount_point().to_string_lossy().to_string();
        let letter = mount.trim_end_matches('\\').to_string();
        if letter.is_empty() {
            continue;
        }
        let kind = if disk.is_removable() {
            "Removable"
        } else {
            match disk.kind() {
                DiskKind::SSD => "SSD",
                DiskKind::HDD => "HDD",
                _ => "SSD",
            }
        }
        .to_string();

        let label = disk.name().to_string_lossy().trim().to_string();
        let fs = disk.file_system().to_string_lossy().to_string();

        by_letter.entry(letter.clone()).or_insert(DriveInfo {
            letter,
            label: if label.is_empty() {
                "Local Disk".to_string()
            } else {
                label
            },
            kind,
            fs: if fs.is_empty() {
                "NTFS".to_string()
            } else {
                fs
            },
            total: disk.total_space(),
            free: disk.available_space(),
        });
    }

    by_letter.into_values().collect()
}

#[tauri::command]
pub fn list_drives() -> Result<Vec<DriveInfo>, AppError> {
    Ok(collect_drives())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_drives_returns_at_least_one_drive() {
        let drives = collect_drives();
        assert!(!drives.is_empty());
        assert!(drives.iter().all(|d| !d.letter.is_empty() && d.total > 0));
    }
}
