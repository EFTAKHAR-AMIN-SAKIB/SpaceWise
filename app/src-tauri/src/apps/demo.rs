//! Sandbox-only demo app ("Demo Notes") so the full uninstall → leftovers → clean flow can be
//! tested in a dev build without touching any real app. Everything lives in
//! `%TEMP%\spacewise-sandbox\apps-demo`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::apps::classify::{app_safety, classify_kind};
use crate::apps::inventory::folder_created_ms;
use crate::apps::model::{AppRecord, AppSource, InstallDateSource, UninstallMethod};
use crate::error::AppError;
use crate::rules::paths::PathResolver;
use crate::sandbox::{default_sandbox_root, is_inside_sandbox};

pub const DEMO_APP_ID: &str = "demo:demo-notes";
pub const DEMO_APP_NAME: &str = "Demo Notes";

pub fn demo_root() -> PathBuf {
    default_sandbox_root().join("apps-demo")
}

/// Path resolver whose AppData / ProgramData / Program Files all point inside the demo root.
pub fn demo_resolver() -> PathResolver {
    PathResolver::for_sandbox(&demo_root())
}

pub fn demo_install_dir(r: &PathResolver) -> PathBuf {
    PathBuf::from(format!(r"{}\programs\Demo Notes", r.local_appdata))
}

fn write(path: &Path, bytes: usize) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, vec![0x5Au8; bytes])?;
    Ok(())
}

/// (Re)creates the demo app and the leftovers it will leave behind, plus decoy folders that
/// must NOT be matched ("Notes", "Demo", "Demo Notes Backup").
pub fn build_demo_fixture() -> Result<(), AppError> {
    let root = demo_root();
    if !is_inside_sandbox(&root, &default_sandbox_root()) {
        return Err(AppError::Internal(
            "Demo root is outside the sandbox.".into(),
        ));
    }
    let _ = fs::remove_dir_all(&root);
    let r = demo_resolver();
    let install = demo_install_dir(&r);
    const MB: usize = 1024 * 1024;

    write(&install.join("DemoNotes.exe"), 2 * MB)?;
    write(&install.join("resources").join("app.dat"), 3 * MB)?;
    // Leftovers (what a real uninstaller often leaves behind).
    write(
        &PathBuf::from(format!(r"{}\Demo Notes\settings.json", r.appdata)),
        2048,
    )?;
    write(
        &PathBuf::from(format!(r"{}\Demo Notes\Cache\data.bin", r.local_appdata)),
        4 * MB,
    )?;
    write(
        &PathBuf::from(format!(r"{}\.demonotes\config.toml", r.user_profile)),
        512,
    )?;
    write(
        &PathBuf::from(format!(r"{}\Demo Notes\shared.dat", r.program_data)),
        MB,
    )?;
    write(
        &PathBuf::from(format!(
            r"{}\microsoft\windows\start menu\programs\Demo Notes\Demo Notes.lnk",
            r.appdata
        )),
        1024,
    )?;
    write(
        &PathBuf::from(format!(r"{}\Demo Notes.lnk", r.desktop)),
        1024,
    )?;
    // Decoys: similar names that belong to "other" software and must never be offered.
    write(
        &PathBuf::from(format!(r"{}\Notes\keep.txt", r.appdata)),
        100,
    )?;
    write(
        &PathBuf::from(format!(r"{}\Demo\keep.txt", r.local_appdata)),
        100,
    )?;
    write(
        &PathBuf::from(format!(r"{}\Demo Notes Backup\keep.txt", r.local_appdata)),
        100,
    )?;
    Ok(())
}

pub fn demo_is_installed() -> bool {
    demo_install_dir(&demo_resolver())
        .join("DemoNotes.exe")
        .is_file()
}

pub fn demo_record() -> AppRecord {
    let r = demo_resolver();
    let install_dir = demo_install_dir(&r);
    let install_date_ms = folder_created_ms(&install_dir);
    let install_date_source = if install_date_ms.is_some() {
        InstallDateSource::FolderCreated
    } else {
        InstallDateSource::Unknown
    };
    let kind = classify_kind(DEMO_APP_NAME, Some("SpaceWise Sandbox"));
    AppRecord {
        id: DEMO_APP_ID.to_string(),
        source: AppSource::Demo,
        name: DEMO_APP_NAME.to_string(),
        publisher: Some("SpaceWise Sandbox".to_string()),
        version: Some("1.0.0".to_string()),
        install_date_ms,
        install_date_source,
        updated_ms: None,
        install_dir: Some(install_dir),
        display_icon: None,
        estimated_bytes: Some(5 * 1024 * 1024),
        uninstall_cmd: None,
        msi_product_code: None,
        kind,
        safety: app_safety(kind, None),
        lock_reason: None,
        method: UninstallMethod::Demo,
    }
}

/// "Uninstalls" the demo app the way a typical uninstaller does: removes the program folder
/// (to the Recycle Bin) and leaves the user data behind.
pub fn simulate_uninstall() -> Result<(), AppError> {
    let install = demo_install_dir(&demo_resolver());
    if !is_inside_sandbox(&install, &default_sandbox_root()) {
        return Err(AppError::Internal(
            "Demo app is outside the sandbox.".into(),
        ));
    }
    if install.exists() {
        trash::delete(&install)
            .map_err(|e| AppError::Internal(format!("Demo uninstall failed: {e}")))?;
    }
    Ok(())
}
