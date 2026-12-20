//! Adds up folder sizes (read-only) for app folders and leftovers.

use std::path::Path;

use jwalk::{Parallelism, WalkDir};

/// Stop counting after this many entries so one huge folder can't stall the Apps page.
const MAX_ENTRIES: usize = 2_000_000;

#[derive(Debug, Default, Clone)]
pub struct FolderStats {
    pub bytes: u64,
    pub files: u64,
    /// `.exe` file names found in the top few levels (used for Prefetch matching).
    pub exe_names: Vec<String>,
}

/// Size of a file, or of every file inside a folder. Links/junctions are not followed.
pub fn measure_path(path: &Path) -> FolderStats {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return FolderStats::default();
    };
    if meta.is_file() {
        return FolderStats {
            bytes: meta.len(),
            files: 1,
            exe_names: Vec::new(),
        };
    }
    if !meta.is_dir() {
        return FolderStats::default();
    }

    let mut stats = FolderStats::default();
    let walker = WalkDir::new(path)
        .skip_hidden(false)
        .follow_links(false)
        .parallelism(Parallelism::Serial);
    for (count, entry) in walker.into_iter().flatten().enumerate() {
        if count >= MAX_ENTRIES {
            break;
        }
        let ft = entry.file_type();
        if !ft.is_file() {
            continue;
        }
        if let Ok(m) = entry.metadata() {
            stats.bytes = stats.bytes.saturating_add(m.len());
            stats.files += 1;
        }
        if entry.depth() <= 3 {
            let name = entry.file_name().to_string_lossy();
            if name.to_lowercase().ends_with(".exe") && stats.exe_names.len() < 64 {
                stats.exe_names.push(name.to_string());
            }
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sandbox::default_sandbox_root;
    use std::fs;

    #[test]
    fn test_measure_sandbox_folder() {
        let root = default_sandbox_root().join("apps-measure-test");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).expect("mkdir");
        fs::write(root.join("app.exe"), vec![1u8; 1000]).expect("exe");
        fs::write(root.join("bin").join("data.bin"), vec![2u8; 500]).expect("data");
        let s = measure_path(&root);
        assert_eq!(s.bytes, 1500);
        assert_eq!(s.files, 2);
        assert_eq!(s.exe_names, vec!["app.exe".to_string()]);
        assert_eq!(measure_path(&root.join("app.exe")).bytes, 1000);
        assert_eq!(measure_path(&root.join("missing")).bytes, 0);
        let _ = fs::remove_dir_all(&root);
    }
}
