use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use rayon::prelude::*;
use tauri::{AppHandle, Emitter, State};

use crate::error::AppError;
use crate::models::{DuplicateCopyDto, DuplicateGroupDto, DuplicateProgress, Item, Safety};
use crate::platform::windows::hardlink_identity;
use crate::scanner::tree::ScanResult;
use crate::state::AppState;

const DEFAULT_DUP_MIN_SIZE: u64 = 1_048_576; // 1 MB
const PARTIAL_CHUNK: usize = 65_536; // 64 KB

fn partial_hash(path: &Path, size: u64) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();

    if size <= (PARTIAL_CHUNK * 2) as u64 {
        let mut buf = Vec::with_capacity(size as usize);
        file.read_to_end(&mut buf).ok()?;
        hasher.update(&buf);
    } else {
        let mut head = vec![0u8; PARTIAL_CHUNK];
        file.read_exact(&mut head).ok()?;
        hasher.update(&head);

        file.seek(SeekFrom::End(-(PARTIAL_CHUNK as i64))).ok()?;
        let mut tail = vec![0u8; PARTIAL_CHUNK];
        file.read_exact(&mut tail).ok()?;
        hasher.update(&tail);
    }
    Some(hasher.finalize().to_hex().to_string())
}

fn full_hash(path: &Path, cancel: &AtomicBool) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 65_536];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hasher.finalize().to_hex().to_string())
}

/// Hard links of one file are the same data on disk, not duplicates: keep one path per
/// (volume serial, file index).
fn drop_hardlink_twins(list: Vec<&Item>) -> Vec<&Item> {
    let keys: Vec<Option<(u32, u64)>> = list
        .par_iter()
        .map(|item| hardlink_identity(Path::new(&item.path)))
        .collect();
    let mut seen: HashSet<(u32, u64)> = HashSet::new();
    list.into_iter()
        .zip(keys)
        .filter(|(_, key)| key.is_none_or(|k| seen.insert(k)))
        .map(|(item, _)| item)
        .collect()
}

pub fn find_duplicates_sync<F>(
    scan: &ScanResult,
    min_size: u64,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Vec<DuplicateGroupDto>
where
    F: Fn(DuplicateProgress) + Send + Sync,
{
    let scan_id = scan.summary.scan_id.clone();

    // Stage 1: Group by exact logical size, skipping Locked, NotRecommended, and cloud placeholders.
    let mut by_size: HashMap<u64, Vec<&Item>> = HashMap::new();
    for item in &scan.items {
        if item.is_dir
            || item.size < min_size
            || item.safety == Safety::Locked
            || item.safety == Safety::NotRecommended
            || item.flags.cloud_placeholder
        {
            continue;
        }
        by_size.entry(item.size).or_default().push(item);
    }

    let size_candidates: Vec<(u64, Vec<&Item>)> = by_size
        .into_iter()
        .filter(|(_, list)| list.len() >= 2)
        .map(|(size, list)| (size, drop_hardlink_twins(list)))
        .filter(|(_, list)| list.len() >= 2)
        .collect();

    if size_candidates.is_empty() || cancel.load(Ordering::Relaxed) {
        return Vec::new();
    }

    let partial_targets: Vec<&Item> = size_candidates
        .iter()
        .flat_map(|(_, list)| list.iter().copied())
        .collect();
    let partial_total = partial_targets.len() as u64;
    let partial_done = AtomicU64::new(0);

    // Stage 2: First + last 64 KB partial blake3 hash
    let partial_results: Vec<Option<(u64, String, &Item)>> = partial_targets
        .par_iter()
        .map(|&item| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let h = partial_hash(Path::new(&item.path), item.size);
            let done = partial_done.fetch_add(1, Ordering::Relaxed) + 1;
            if done == partial_total || done.is_multiple_of(25) {
                on_progress(DuplicateProgress {
                    scan_id: scan_id.clone(),
                    stage: "partial_hash".to_string(),
                    done,
                    total: partial_total,
                });
            }
            h.map(|ph| (item.size, ph, item))
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Vec::new();
    }

    let mut by_partial: HashMap<(u64, String), Vec<&Item>> = HashMap::new();
    for entry in partial_results.into_iter().flatten() {
        by_partial
            .entry((entry.0, entry.1))
            .or_default()
            .push(entry.2);
    }

    let full_targets: Vec<&Item> = by_partial
        .into_values()
        .filter(|list| list.len() >= 2)
        .flatten()
        .collect();

    if full_targets.is_empty() || cancel.load(Ordering::Relaxed) {
        return Vec::new();
    }

    let full_total = full_targets.len() as u64;
    let full_done = AtomicU64::new(0);

    // Stage 3: Full streaming blake3 hash
    let full_results: Vec<Option<(u64, String, &Item)>> = full_targets
        .par_iter()
        .map(|&item| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let h = full_hash(Path::new(&item.path), &cancel);
            let done = full_done.fetch_add(1, Ordering::Relaxed) + 1;
            if done == full_total || done.is_multiple_of(10) {
                on_progress(DuplicateProgress {
                    scan_id: scan_id.clone(),
                    stage: "full_hash".to_string(),
                    done,
                    total: full_total,
                });
            }
            h.map(|fh| (item.size, fh, item))
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Vec::new();
    }

    let mut by_full: HashMap<(u64, String), Vec<&Item>> = HashMap::new();
    for entry in full_results.into_iter().flatten() {
        by_full
            .entry((entry.0, entry.1))
            .or_default()
            .push(entry.2);
    }

    let mut groups: Vec<DuplicateGroupDto> = by_full
        .into_iter()
        .filter(|(_, list)| list.len() >= 2)
        .map(|((size_each, hash), list)| {
            let wasted_bytes = size_each.saturating_mul((list.len() - 1) as u64);
            let mut copies: Vec<DuplicateCopyDto> = list
                .into_iter()
                .map(|i| DuplicateCopyDto {
                    item_id: i.id,
                    name: i.name.clone(),
                    path: i.path.clone(),
                    modified: i.modified,
                    safety: i.safety,
                })
                .collect();
            copies.sort_by_key(|c| std::cmp::Reverse(c.modified));
            DuplicateGroupDto {
                hash,
                size_each,
                wasted_bytes,
                copies,
            }
        })
        .collect();

    groups.sort_by_key(|g| std::cmp::Reverse(g.wasted_bytes));
    groups
}

#[tauri::command]
pub async fn find_duplicates(
    app: AppHandle,
    state: State<'_, AppState>,
    scan_id: String,
    min_size: Option<u64>,
) -> Result<Vec<DuplicateGroupDto>, AppError> {
    let scan = {
        let guard = state
            .scans
            .lock()
            .map_err(|e| AppError::Internal(format!("Scan lock poisoned: {e}")))?;
        guard
            .get(&scan_id)
            .cloned()
            .ok_or_else(|| AppError::ScanNotFound(scan_id.clone()))?
    };

    let cancel_key = format!("dup:{scan_id}");
    let cancel_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut flags) = state.cancel_flags.lock() {
        flags.insert(cancel_key.clone(), Arc::clone(&cancel_flag));
    }

    let threshold = min_size.unwrap_or(DEFAULT_DUP_MIN_SIZE);
    let app_clone = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        find_duplicates_sync(&scan, threshold, cancel_flag, move |prog| {
            let _ = app_clone.emit("dup://progress", prog);
        })
    })
    .await
    .map_err(|e| AppError::Internal(format!("Duplicate worker panicked: {e}")))?;

    if let Ok(mut flags) = state.cancel_flags.lock() {
        flags.remove(&cancel_key);
    }

    Ok(result)
}

#[tauri::command]
pub fn cancel_duplicates(state: State<'_, AppState>, scan_id: String) -> Result<(), AppError> {
    let cancel_key = format!("dup:{scan_id}");
    if let Ok(flags) = state.cancel_flags.lock() {
        if let Some(flag) = flags.get(&cancel_key) {
            flag.store(true, Ordering::Relaxed);
        }
    }
    Ok(())
}
