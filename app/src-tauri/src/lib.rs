pub mod apps;
pub mod cleaner;
pub mod commands;
pub mod db;
pub mod error;
pub mod models;
pub mod platform;
pub mod projects;
pub mod rules;
pub mod sandbox;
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

    let app_state = AppState {
        sandbox_mode: sandbox::is_sandbox_mode(),
        ..Default::default()
    };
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
            commands::scan::scan_sandbox,
            commands::scan::get_scan_growth,
            commands::results::get_summary,
            commands::results::get_tree_children,
            commands::results::get_items,
            commands::results::get_rule_groups,
            commands::projects::get_projects,
            commands::ai_tools::get_ai_tools,
            commands::clean::preflight_clean,
            commands::clean::execute_clean,
            commands::clean::backup_items,
            commands::clean::run_official_command,
            commands::history::get_history,
            commands::history::restore_history_item,
            commands::history::get_recycle_bin_info,
            commands::history::empty_recycle_bin,
            commands::history::open_recycle_bin,
            commands::duplicates::find_duplicates,
            commands::duplicates::cancel_duplicates,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::pick_folder,
            commands::system::is_admin,
            commands::system::relaunch_as_admin,
            commands::system::close_app,
            commands::apps::list_installed_apps,
            commands::apps::measure_installed_apps,
            commands::apps::get_app_icons,
            commands::apps::get_app_details,
            commands::apps::close_app_processes,
            commands::uninstall::start_uninstall,
            commands::uninstall::get_uninstall_status,
            commands::uninstall::find_app_leftovers,
            commands::uninstall::delete_app_leftovers,
            commands::apps::open_app_location,
            commands::apps::open_store_app_settings,
            commands::apps::reset_demo_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SpaceWise application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::system::build_app_info;
    use crate::models::{Category, ItemsFilter, Safety, ScanMode};
    use crate::sandbox::{build_sandbox_fixture, default_sandbox_root};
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
        let sb = default_sandbox_root().join("phase2-scan-test");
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

    #[test]
    fn test_sandbox_golden_classification() {
        let root = default_sandbox_root().join("phase3-golden-test");
        let _ = fs::remove_dir_all(&root);
        build_sandbox_fixture(&root).expect("build golden fixture");

        let res = run_scan_sync(
            "golden".to_string(),
            ScanMode::Full,
            vec![root.to_string_lossy().to_string()],
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .expect("golden scan succeeds")
        .expect("not cancelled");

        assert!(res.summary.by_safety.safe > 0, "Expected safe bytes > 0");
        assert!(
            res.summary.by_safety.rebuildable > 0,
            "Expected rebuildable bytes > 0"
        );
        assert!(
            res.summary.by_safety.not_recommended > 0,
            "Expected not_recommended bytes > 0"
        );
        assert!(!res.rule_groups.is_empty(), "Expected non-empty rule_groups");

        let find_node_safety = |suffix: &str| -> Safety {
            let suffix_lower = suffix.to_lowercase();
            if let Some(item) = res
                .items
                .iter()
                .find(|i| i.path.to_lowercase().ends_with(&suffix_lower))
            {
                return item.safety;
            }
            if let Some(node) = res
                .nodes
                .iter()
                .find(|n| n.path.to_lowercase().ends_with(&suffix_lower))
            {
                return node.safety;
            }
            panic!("Fixture path not found in scan result: {suffix}");
        };

        let golden_table: [(&str, Safety); 18] = [
            (r"FakeWindows\System32", Safety::Locked),
            (r"FakeWindows\Temp\x.tmp", Safety::Safe),
            (r"FakeProfile\AppData\Local\Temp\old_junk.tmp", Safety::Safe),
            (r"FakeProfile\AppData\Local\Temp\fresh.tmp", Safety::Review),
            (
                r"FakeProfile\AppData\Local\Google\Chrome\User Data\Default\Cache",
                Safety::Safe,
            ),
            (
                r"FakeProfile\AppData\Local\Google\Chrome\User Data",
                Safety::NotRecommended,
            ),
            (
                r"FakeProfile\AppData\Roaming\Antigravity\Cache",
                Safety::Safe,
            ),
            (
                r"FakeProfile\.gemini\antigravity\conversations",
                Safety::NotRecommended,
            ),
            (
                r"FakeProfile\.gemini\antigravity\brain",
                Safety::NotRecommended,
            ),
            (
                r"FakeProfile\.gemini\antigravity-backup",
                Safety::Review,
            ),
            (r"FakeProfile\.claude\settings.json", Safety::NotRecommended),
            (r"FakeProfile\Projects\web-app\node_modules", Safety::Rebuildable),
            (r"FakeProfile\Projects\web-app\.next", Safety::Rebuildable),
            (r"FakeProfile\Projects\web-app\dist", Safety::Rebuildable),
            (r"FakeProfile\Projects\web-app\.env", Safety::NotRecommended),
            (
                r"FakeProfile\Projects\dist-not-ignored\dist",
                Safety::Review,
            ),
            (r"FakeProfile\Projects\rust-tool\target", Safety::Rebuildable),
            (
                r"FakeProfile\AppData\Local\Docker\wsl\disk\docker_data.vhdx",
                Safety::NotRecommended,
            ),
        ];

        for (suffix, expected) in golden_table {
            let actual = find_node_safety(suffix);
            assert_eq!(
                actual, expected,
                "Mismatch for fixture '{suffix}': expected {expected:?}, got {actual:?}"
            );
        }

        // Phase 6 check: projects and AI tools detected in sandbox scan
        let detected_projects = res.projects.lock().expect("projects lock");
        assert!(
            detected_projects.iter().any(|p| p.name == "web-app" && p.rebuildable > 0),
            "Expected web-app project with rebuildable artifacts"
        );
        assert!(
            detected_projects.iter().any(|p| p.name == "rust-tool"),
            "Expected rust-tool project"
        );
        drop(detected_projects);

        let ai_tools = crate::commands::ai_tools::build_ai_tools(&res);
        assert!(
            ai_tools.iter().any(|t| t.id == "antigravity"),
            "Expected Antigravity detected in AI tools"
        );
        assert!(
            ai_tools.iter().any(|t| t.id == "claude-code"),
            "Expected Claude Code detected in AI tools"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_cleaning_preflight_blocks_locked_and_unconfirmed_and_cleans_sandbox_safe() {
        let root = default_sandbox_root().join("phase7-clean-test");
        let _ = fs::remove_dir_all(&root);
        build_sandbox_fixture(&root).expect("build phase7 fixture");

        let res = run_scan_sync(
            "clean-test".to_string(),
            ScanMode::Full,
            vec![root.to_string_lossy().to_string()],
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .expect("scan ok")
        .expect("not cancelled");

        let locked_node = res
            .nodes
            .iter()
            .find(|n| n.path.to_lowercase().ends_with(r"fakewindows\system32"))
            .expect("locked FakeWindows\\System32");
        let safe_item = res
            .items
            .iter()
            .find(|i| i.path.to_lowercase().ends_with(r"fakeprofile\appdata\local\temp\old_junk.tmp"))
            .expect("safe old_junk.tmp");
        let notrec_item = res
            .items
            .iter()
            .find(|i| i.path.to_lowercase().ends_with(r"fakeprofile\projects\web-app\.env"))
            .expect("not_recommended .env");

        // 1. Preflight without override must block both Locked and NotRecommended, and allow Safe
        let (report1, _) = crate::cleaner::preflight::run_preflight(
            &res,
            &[locked_node.id, notrec_item.id, safe_item.id],
            &[],
            true,
        )
        .expect("preflight 1 ok");

        assert_eq!(report1.ok.len(), 1);
        assert_eq!(report1.ok[0].item_id, safe_item.id);
        assert_eq!(report1.blocked.len(), 2);
        assert!(report1.blocked.iter().any(|b| b.item_id == locked_node.id));
        assert!(report1.blocked.iter().any(|b| b.item_id == notrec_item.id));

        // 2. Backup zip of .env succeeds inside sandbox
        let backup_dir = root.join("backups");
        let zip_path = crate::cleaner::backup::create_backup_zip(
            &res,
            &[notrec_item.id],
            Some(&backup_dir.to_string_lossy()),
            true,
        )
        .expect("backup zip created");
        assert!(std::path::Path::new(&zip_path).exists());

        // 3. Execute Safe item in sandbox
        let (_, plan2) = crate::cleaner::preflight::run_preflight(
            &res,
            &[safe_item.id],
            &[],
            true,
        )
        .expect("preflight 2 ok");
        let clean_res = crate::cleaner::executor::execute_plan(
            &plan2,
            crate::models::CleanMode::PermanentSafeOnly,
            true,
            |_| {},
        );
        assert_eq!(clean_res.cleaned_count, 1);
        assert_eq!(clean_res.skipped_count, 0);
        assert!(!std::path::Path::new(&safe_item.path).exists());

        // 4. Verify live scan pruning removes cleaned item and reduces summary/groups
        let mut cleaned_ids = std::collections::HashSet::new();
        cleaned_ids.insert(safe_item.id);
        let pruned = res.without_cleaned_items(&cleaned_ids);
        assert!(pruned.summary.by_safety.safe < res.summary.by_safety.safe);
        assert!(!pruned.items.iter().any(|i| i.id == safe_item.id));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_duplicate_finder_sandbox_no_false_positives() {
        let root = default_sandbox_root().join("phase8-dup-test");
        let _ = fs::remove_dir_all(&root);
        build_sandbox_fixture(&root).expect("build phase8 fixture");

        // Ensure Documents\a.pdf & Downloads\a (1).pdf are > 1 MB; add a different file of exact same 1,100,000 size
        let same_size_diff = root.join(r"FakeProfile\Documents\different_content.pdf");
        fs::write(&same_size_diff, vec![0x9F; 1_100_000]).expect("write different content");

        let res = run_scan_sync(
            "dup-test".to_string(),
            ScanMode::Full,
            vec![root.to_string_lossy().to_string()],
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .expect("scan ok")
        .expect("not cancelled");

        let groups = crate::commands::duplicates::find_duplicates_sync(
            &res,
            1_000_000,
            Arc::new(AtomicBool::new(false)),
            |_| {},
        );
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].copies.len(), 2);
        assert!(groups[0].copies.iter().all(|c| c.name == "a.pdf" || c.name == "a (1).pdf"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_excluded_folder_skipped_and_admin_check() {
        let _elevated = crate::platform::windows::is_elevated();

        let root = default_sandbox_root().join("phase9-exclude-test");
        let _ = fs::remove_dir_all(&root);
        let keep_dir = root.join("keep");
        let skip_dir = root.join("skip_me");
        fs::create_dir_all(&keep_dir).expect("keep dir");
        fs::create_dir_all(&skip_dir).expect("skip dir");
        fs::write(keep_dir.join("visible.bin"), vec![1u8; 1_100_000]).expect("visible");
        fs::write(skip_dir.join("hidden.bin"), vec![2u8; 1_100_000]).expect("hidden");

        let res = crate::scanner::walker::run_scan_sync_with_exclusions(
            "exclude-test".to_string(),
            ScanMode::Full,
            vec![root.to_string_lossy().to_string()],
            &[skip_dir.to_string_lossy().to_string()],
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .expect("scan ok")
        .expect("not cancelled");

        assert_eq!(res.summary.total_files, 1);
        assert!(!res.items.iter().any(|i| i.name == "hidden.bin"));
        assert!(res.items.iter().any(|i| i.name == "visible.bin"));

        let _ = fs::remove_dir_all(&root);
    }
}
