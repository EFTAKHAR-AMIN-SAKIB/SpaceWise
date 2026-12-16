pub mod commands;
pub mod error;
pub mod models;
pub mod platform;
pub mod scanner;
pub mod state;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let app_state = AppState::default();
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        sandbox_mode = app_state.sandbox_mode,
        "Starting SpaceWise"
    );

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::system::get_app_info,
            commands::system::open_in_explorer,
            commands::drives::list_drives,
            commands::scan::start_scan,
            commands::scan::cancel_scan,
            commands::results::get_summary,
            commands::results::get_tree_children,
            commands::results::get_items,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SpaceWise application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::system::build_app_info;
    use crate::models::{Category, ItemsFilter, Safety, ScanMode};
    use crate::scanner::walker::run_scan_sync;
    use std::fs;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    #[test]
    fn test_default_state_sandbox_in_debug() {
        let state = AppState::default();
        assert_eq!(state.sandbox_mode, cfg!(debug_assertions));
    }

    #[test]
    fn test_app_info_returns_version() {
        let state = AppState::default();
        let info = build_app_info(&state);
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn test_scanner_on_sandbox_fixture_and_cancel() {
        let sb = std::env::temp_dir()
            .join("spacewise-sandbox")
            .join("phase2-scan-test");
        let _ = fs::remove_dir_all(&sb);
        let sub_shots = sb.join("Pictures").join("Screenshots");
        let sub_dl = sb.join("Downloads");
        fs::create_dir_all(&sub_shots).expect("create screenshots dir");
        fs::create_dir_all(&sub_dl).expect("create downloads dir");

        fs::write(sub_shots.join("Screenshot 2026-12-16.png"), vec![1u8; 4096])
            .expect("write screenshot");
        fs::write(sub_dl.join("my-app-setup.exe"), vec![2u8; 8192]).expect("write installer");
        let big_file = sb.join("big-clip.mp4");
        fs::write(&big_file, vec![3u8; 1_200_000]).expect("write big video");

        let cancel = Arc::new(AtomicBool::new(false));
        let res = run_scan_sync(
            "test-scan".to_string(),
            ScanMode::Full,
            vec![sb.to_string_lossy().to_string()],
            cancel,
            |_| {},
        )
        .expect("scan succeeds")
        .expect("not cancelled");

        assert_eq!(res.summary.total_files, 3);
        assert!(res.summary.total_on_disk >= 1_200_000);
        // Unknown = Review in Phase 2
        assert_eq!(res.summary.by_safety.safe, 0);
        assert_eq!(res.summary.by_safety.review, res.summary.total_on_disk);
        assert!(res.items.iter().all(|i| i.safety == Safety::Review));

        let roots = res.get_tree_children(None);
        assert_eq!(roots.len(), 1);
        let children = res.get_tree_children(Some(roots[0].id));
        assert!(children.len() >= 3);

        let videos = res.query_items(
            &ItemsFilter {
                category: Some(Category::Videos),
                ..Default::default()
            },
            None,
            0,
            50,
        );
        assert_eq!(videos.total, 1);

        // Verify cancel discards results immediately
        let cancel_now = Arc::new(AtomicBool::new(true));
        let cancelled = run_scan_sync(
            "test-cancel".to_string(),
            ScanMode::Full,
            vec![sb.to_string_lossy().to_string()],
            cancel_now,
            |_| {},
        )
        .expect("cancel call ok");
        assert!(cancelled.is_none());

        let _ = fs::remove_dir_all(&sb);
    }
}
