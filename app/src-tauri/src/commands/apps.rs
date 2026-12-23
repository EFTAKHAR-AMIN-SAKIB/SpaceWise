//! Tauri commands for the Apps page. The UI sends app / leftover ids only; every path and
//! uninstall command is re-resolved here and every safety rule is re-checked before acting.

use std::collections::HashMap;
use std::sync::MutexGuard;

use rayon::prelude::*;
use tauri::State;

use crate::apps::demo::{self, build_demo_fixture, demo_is_installed, demo_record};
use crate::apps::icons::{icon_data_url, icon_source};
use crate::apps::inspect::{inspect_app, SystemInspectionSnapshot};
use crate::apps::inventory::read_installed_apps;
use crate::apps::measure::measure_path;
use crate::apps::model::{AppDetails, AppMeasurement, AppRecord, InstalledApp, SizeSource};
use crate::apps::store::{logo_data_url, open_windows_apps_settings, read_store_apps};
use crate::apps::usage::{
    last_used_from_prefetch, read_prefetch, read_userassist, running_exes, running_in_dir,
    usage_tokens, RunningExe, UsageIndex,
};
use crate::apps::AppsState;
use crate::commands::run_blocking;
use crate::error::AppError;
use crate::platform::windows::open_path_in_explorer;
use crate::rules::paths::{normalize_path, PathResolver};
use crate::state::AppState;

pub(crate) fn apps_lock(state: &AppState) -> Result<MutexGuard<'_, AppsState>, AppError> {
    state
        .apps
        .lock()
        .map_err(|e| AppError::Internal(format!("Apps lock poisoned: {e}")))
}

fn to_dto(rec: &AppRecord, usage: &UsageIndex, running: &[RunningExe]) -> InstalledApp {
    let running_processes = rec
        .install_dir
        .as_deref()
        .map(|d| running_in_dir(d, running))
        .unwrap_or_default();
    InstalledApp {
        id: rec.id.clone(),
        name: rec.name.clone(),
        publisher: rec.publisher.clone(),
        version: rec.version.clone(),
        install_date_ms: rec.install_date_ms,
        install_date_source: rec.install_date_source,
        updated_ms: rec.updated_ms,
        install_dir: rec
            .install_dir
            .as_ref()
            .map(|d| d.to_string_lossy().to_string()),
        size_bytes: rec.estimated_bytes.unwrap_or(0),
        size_source: if rec.estimated_bytes.is_some() {
            SizeSource::Estimated
        } else {
            SizeSource::Unknown
        },
        last_used_ms: usage.last_used(rec.install_dir.as_deref(), &usage_tokens(rec)),
        running: !running_processes.is_empty(),
        running_processes,
        kind: rec.kind,
        safety: rec.safety,
        lock_reason: rec.lock_reason,
        per_user: rec.per_user(),
        method: rec.method,
        is_demo: rec.is_demo(),
    }
}

/// Fast pass: the installed-app list with running state and Start-menu usage.
#[tauri::command]
pub async fn list_installed_apps(
    state: State<'_, AppState>,
) -> Result<Vec<InstalledApp>, AppError> {
    let sandbox = state.sandbox_mode;
    let records = run_blocking(move || {
        let resolver = PathResolver::for_system();
        let mut records = read_installed_apps(&resolver);
        records.extend(read_store_apps(&resolver));
        if sandbox {
            if !demo::demo_root().exists() {
                build_demo_fixture()?;
            }
            if demo_is_installed() {
                records.insert(0, demo_record());
            }
        }
        Ok(records)
    })
    .await?;

    let dtos = {
        let recs = records.clone();
        run_blocking(move || {
            let usage = read_userassist();
            let running = running_exes();
            Ok(recs
                .iter()
                .map(|r| to_dto(r, &usage, &running))
                .collect::<Vec<_>>())
        })
        .await?
    };

    let mut apps = apps_lock(&state)?;
    apps.listed = records.into_iter().map(|r| (r.id.clone(), r)).collect();
    apps.inspection_snapshot = None;
    apps.details_cache.clear();
    Ok(dtos)
}

/// Deep, read-only background activity, startup, services, privacy permissions, firewall rules,
/// and offline Authenticode signature details for one installed app.
#[tauri::command]
pub async fn get_app_details(
    state: State<'_, AppState>,
    app_id: String,
) -> Result<AppDetails, AppError> {
    let (rec, cached_details, cached_snapshot) = {
        let guard = apps_lock(&state)?;
        let rec = guard.listed.get(&app_id).cloned().ok_or_else(|| {
            AppError::InvalidInput("This app list is out of date. Please refresh it.".into())
        })?;
        (
            rec,
            guard.details_cache.get(&app_id).cloned(),
            guard.inspection_snapshot.clone(),
        )
    };

    if let Some(mut details) = cached_details {
        let install_dir = rec.install_dir.clone();
        let running_processes = run_blocking(move || {
            let running = running_exes();
            Ok(install_dir
                .as_deref()
                .map(|d| running_in_dir(d, &running))
                .unwrap_or_default())
        })
        .await?;
        details.running = !running_processes.is_empty();
        if !details.running {
            for p in &mut details.privacy_access {
                p.in_use_now = false;
            }
        }
        details.running_processes = running_processes;
        return Ok(details);
    }

    let snapshot = match cached_snapshot {
        Some(snap) => snap,
        None => {
            let snap =
                run_blocking(|| Ok(SystemInspectionSnapshot::capture(&PathResolver::for_system())))
                    .await?;
            apps_lock(&state)?.inspection_snapshot = Some(snap.clone());
            snap
        }
    };

    let details = run_blocking(move || {
        let running = running_exes();
        Ok(inspect_app(&rec, &snapshot, &running))
    })
    .await?;

    apps_lock(&state)?
        .details_cache
        .insert(app_id, details.clone());
    Ok(details)
}

/// Slow pass: real folder sizes + Prefetch usage (Prefetch only readable as administrator).
#[tauri::command]
pub async fn measure_installed_apps(
    state: State<'_, AppState>,
) -> Result<Vec<AppMeasurement>, AppError> {
    let records: Vec<AppRecord> = apps_lock(&state)?.listed.values().cloned().collect();
    run_blocking(move || {
        let resolver = PathResolver::for_system();
        let prefetch = read_prefetch(std::path::Path::new(&resolver.windir));
        let usage = read_userassist();
        Ok(records
            .par_iter()
            .map(|rec| {
                let est = rec.estimated_bytes;
                let fallback_source = if est.is_some() {
                    SizeSource::Estimated
                } else {
                    SizeSource::Unknown
                };
                let ua = usage.last_used(rec.install_dir.as_deref(), &usage_tokens(rec));
                match rec.install_dir.as_deref().filter(|d| d.is_dir()) {
                    Some(dir) => {
                        let stats = measure_path(dir);
                        let pf = last_used_from_prefetch(&stats.exe_names, &prefetch);
                        let (size_bytes, size_source) = if stats.bytes > 0 {
                            (stats.bytes, SizeSource::Measured)
                        } else {
                            (est.unwrap_or(0), fallback_source)
                        };
                        AppMeasurement {
                            id: rec.id.clone(),
                            size_bytes,
                            size_source,
                            last_used_ms: ua.max(pf),
                        }
                    }
                    None => AppMeasurement {
                        id: rec.id.clone(),
                        size_bytes: est.unwrap_or(0),
                        size_source: fallback_source,
                        last_used_ms: ua,
                    },
                }
            })
            .collect())
    })
    .await
}

pub(crate) fn listed_record(state: &AppState, app_id: &str) -> Result<AppRecord, AppError> {
    apps_lock(state)?
        .listed
        .get(app_id)
        .cloned()
        .ok_or_else(|| {
            AppError::InvalidInput("This app list is out of date. Please refresh it.".into())
        })
}

/// Closes (gracefully, then forcefully) only the programs running from this app's own folder.
#[tauri::command]
pub async fn close_app_processes(
    state: State<'_, AppState>,
    app_id: String,
) -> Result<String, AppError> {
    let rec = listed_record(&state, &app_id)?;
    run_blocking(move || {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let dir = rec.install_dir.clone().ok_or_else(|| {
            AppError::InvalidInput("SpaceWise doesn't know this app's folder.".into())
        })?;
        let windir = PathResolver::for_system().windir;
        let targets = |all: &[RunningExe]| -> Vec<u32> {
            let root = normalize_path(&dir);
            all.iter()
                .filter(|r| crate::apps::usage::is_inside(&r.path_norm, &root))
                .filter(|r| !crate::apps::usage::is_inside(&r.path_norm, &windir))
                .map(|r| r.pid)
                .collect()
        };
        let wait_gone = |secs: u64| {
            let start = std::time::Instant::now();
            loop {
                if targets(&running_exes()).is_empty() {
                    return true;
                }
                if start.elapsed().as_secs() >= secs {
                    return false;
                }
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        };
        for force in [false, true] {
            let pids = targets(&running_exes());
            if pids.is_empty() {
                return Ok(format!("{} is closed.", rec.name));
            }
            for pid in pids {
                let mut cmd = std::process::Command::new("taskkill");
                if force {
                    cmd.arg("/F");
                }
                let _ = cmd
                    .args(["/PID", &pid.to_string(), "/T"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
            if wait_gone(if force { 3 } else { 6 }) {
                return Ok(format!("{} is closed.", rec.name));
            }
        }
        Err(AppError::InvalidInput(format!(
            "{} is still running. Please close it yourself and try again.",
            rec.name
        )))
    })
    .await
}

/// Opens an app's folder, or one of its leftovers, in File Explorer.
#[tauri::command]
pub fn open_app_location(
    state: State<'_, AppState>,
    app_id: String,
    leftover_id: Option<u32>,
) -> Result<(), AppError> {
    let apps = apps_lock(&state)?;
    let path = match leftover_id {
        Some(lid) => apps
            .leftovers
            .get(&app_id)
            .and_then(|list| list.iter().find(|r| r.dto.id == lid))
            .map(|r| r.path.clone()),
        None => apps.listed.get(&app_id).and_then(|r| r.install_dir.clone()),
    }
    .ok_or_else(|| AppError::InvalidInput("SpaceWise doesn't know where this is.".into()))?;
    drop(apps);
    if !path.exists() {
        return Err(AppError::InvalidInput(
            "That folder no longer exists.".into(),
        ));
    }
    open_path_in_explorer(&path)
}

/// Opens Windows Settings → Apps (Store apps are removed there, by Windows itself).
#[tauri::command]
pub fn open_store_app_settings() -> Result<(), AppError> {
    open_windows_apps_settings()
        .map_err(|e| AppError::Internal(format!("Could not open Windows Settings ({e}).")))
}

/// Sandbox only: puts the "Demo Notes" app (and its future leftovers) back.
#[tauri::command]
pub async fn reset_demo_app(state: State<'_, AppState>) -> Result<(), AppError> {
    if !state.sandbox_mode {
        return Err(AppError::InvalidInput(
            "The demo app only exists in sandbox mode.".into(),
        ));
    }
    run_blocking(build_demo_fixture).await?;
    let mut apps = apps_lock(&state)?;
    apps.uninstalling.remove(demo::DEMO_APP_ID);
    apps.leftovers.remove(demo::DEMO_APP_ID);
    Ok(())
}

/// Real app icons as PNG data URLs, by app id (read-only; apps without a readable icon are
/// left out and keep their letter avatar). Icons are cached for the session.
#[tauri::command]
pub async fn get_app_icons(
    state: State<'_, AppState>,
) -> Result<HashMap<String, String>, AppError> {
    let (records, cache) = {
        let guard = apps_lock(&state)?;
        let records: Vec<AppRecord> = guard.listed.values().cloned().collect();
        (records, guard.icon_cache.clone())
    };
    let (icons, cache) = run_blocking(move || {
        use windows::Win32::System::Com::{
            CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
        };
        // SAFETY: per-thread COM init for the shell icon APIs; balanced below when it succeeded.
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let mut cache = cache;
        let mut icons = HashMap::new();
        for rec in &records {
            if rec.store_family().is_some() {
                if let Some(url) = rec.display_icon.as_deref().and_then(|p| {
                    cache
                        .entry(p.to_string())
                        .or_insert_with(|| logo_data_url(std::path::Path::new(p)))
                        .clone()
                }) {
                    icons.insert(rec.id.clone(), url);
                }
                continue;
            }
            let Some((path, index)) = icon_source(rec) else {
                continue;
            };
            let key = format!("{}|{index}", normalize_path(&path));
            let url = cache
                .entry(key)
                .or_insert_with(|| icon_data_url(&path, index))
                .clone();
            if let Some(url) = url {
                icons.insert(rec.id.clone(), url);
            }
        }
        if com.is_ok() {
            // SAFETY: balances the successful CoInitializeEx on this same thread.
            unsafe { CoUninitialize() };
        }
        Ok((icons, cache))
    })
    .await?;
    apps_lock(&state)?.icon_cache = cache;
    Ok(icons)
}
