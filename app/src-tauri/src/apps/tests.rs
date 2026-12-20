//! End-to-end tests of the leftover finder/cleaner on the sandbox demo app.

use std::fs;
use std::path::{Path, PathBuf};

use super::demo::{build_demo_fixture, demo_install_dir, demo_record, demo_resolver, demo_root};
use super::leftover_clean::{delete_leftovers, DeleteRequest};
use super::leftovers::{find_leftovers, LeftoverContext};
use super::model::{AppLeftover, LeftoverConfidence, LeftoverKind, LeftoverRecord};
use crate::models::Safety;
use crate::rules::classify::Classifier;
use crate::rules::loader::load_default_rules;
use crate::sandbox::{default_sandbox_root, is_inside_sandbox};

/// Test-only remover: permanent delete, and only inside the sandbox.
fn sandbox_remove(path: &Path) -> Result<(), String> {
    assert!(
        is_inside_sandbox(path, &default_sandbox_root()),
        "test tried to touch {path:?}"
    );
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|e| e.to_string())
    } else {
        fs::remove_file(path).map_err(|e| e.to_string())
    }
}

fn ends_with(l: &AppLeftover, suffix: &str) -> bool {
    l.path.to_lowercase().ends_with(&suffix.to_lowercase())
}

// One test drives the whole flow: the demo fixture is shared on disk, so the steps must not
// run in parallel.
#[test]
fn test_demo_uninstall_leftovers_flow() {
    build_demo_fixture().expect("fixture");
    let resolver = demo_resolver();
    let classifier = Classifier::new(resolver.clone(), load_default_rules().expect("rules"));
    let app = demo_record();

    // Simulate the official uninstaller: program folder removed, user data left behind.
    fs::remove_dir_all(demo_install_dir(&resolver)).expect("remove install dir");

    let ctx = LeftoverContext {
        resolver: &resolver,
        classifier: &classifier,
        other_apps: &[],
        running: &[],
    };
    let found = find_leftovers(&app, &ctx);
    let dtos: Vec<&AppLeftover> = found.iter().map(|r| &r.dto).collect();

    let roaming = dtos
        .iter()
        .find(|l| ends_with(l, r"appdata\roaming\demo notes"))
        .expect("roaming");
    assert_eq!(roaming.kind, LeftoverKind::AppData);
    assert_eq!(roaming.confidence, LeftoverConfidence::High);
    assert_eq!(roaming.safety, Safety::Review);

    let local = dtos
        .iter()
        .find(|l| ends_with(l, r"appdata\local\demo notes"))
        .expect("local");
    assert!(local.size_bytes >= 4 * 1024 * 1024);

    let dot = dtos
        .iter()
        .find(|l| ends_with(l, r"\.demonotes"))
        .expect("dot folder");
    assert_eq!(dot.confidence, LeftoverConfidence::Low);

    let pd = dtos
        .iter()
        .find(|l| ends_with(l, r"fakeprogramdata\demo notes"))
        .expect("programdata");
    assert_eq!(
        pd.safety,
        Safety::Locked,
        "ProgramData stays Locked (remove by hand)"
    );
    assert!(pd.lock_reason.is_some());

    assert!(dtos
        .iter()
        .any(|l| l.kind == LeftoverKind::StartMenu && ends_with(l, r"programs\demo notes")));
    assert!(dtos
        .iter()
        .any(|l| l.kind == LeftoverKind::Desktop && ends_with(l, "demo notes.lnk")));

    // Decoys with similar names are never offered.
    for decoy in [r"roaming\notes", r"local\demo", "demo notes backup"] {
        assert!(
            !dtos.iter().any(|l| ends_with(l, decoy)),
            "decoy matched: {decoy}"
        );
    }
    // Nothing outside the demo root.
    assert!(found
        .iter()
        .all(|r| is_inside_sandbox(&r.path, &demo_root())));

    // Another installed app with the same name claims the folders → nothing is offered.
    let twin = [demo_record()];
    let ctx_twin = LeftoverContext {
        resolver: &resolver,
        classifier: &classifier,
        other_apps: &twin,
        running: &[],
    };
    assert!(find_leftovers(&app, &ctx_twin).is_empty());

    // Delete everything that was found (incl. the Locked one): Locked must be skipped.
    let ids: Vec<u32> = found.iter().map(|r| r.dto.id).collect();
    let req = DeleteRequest {
        ids: &ids,
        override_ids: &[],
        sandbox_mode: true,
        sandbox_root: &default_sandbox_root(),
        history_tag: "app-leftover:Demo Notes",
    };
    let (res, history) = delete_leftovers(&found, &req, &ctx, &sandbox_remove);
    assert_eq!(
        res.skipped_count, 1,
        "only the Locked ProgramData folder is skipped: {:?}",
        res.outcomes
    );
    assert_eq!(res.cleaned_count as usize, found.len() - 1);
    assert_eq!(history.len(), found.len());
    assert!(!Path::new(&roaming.path).exists());
    assert!(Path::new(&pd.path).exists(), "Locked folder must remain");
    // Decoys untouched.
    assert!(PathBuf::from(format!(r"{}\Notes\keep.txt", resolver.appdata)).exists());

    // Sandbox mode blocks anything outside the sandbox, even if it were found.
    let outside = LeftoverRecord {
        dto: AppLeftover {
            id: 99,
            path: r"C:\spacewise-test-never-exists\x".into(),
            name: "x".into(),
            kind: LeftoverKind::AppData,
            is_dir: true,
            size_bytes: 0,
            confidence: LeftoverConfidence::High,
            safety: Safety::Review,
            lock_reason: None,
            in_use: false,
        },
        path: PathBuf::from(r"C:\spacewise-test-never-exists\x"),
    };
    let req_out = DeleteRequest { ids: &[99], ..req };
    let (res_out, _) = delete_leftovers(&[outside], &req_out, &ctx, &sandbox_remove);
    assert_eq!(res_out.cleaned_count, 0);
    assert_eq!(
        res_out.outcomes[0].reason.as_deref(),
        Some("Blocked by Sandbox Mode.")
    );

    let _ = fs::remove_dir_all(demo_root());
}

/// Read-only diagnostic: prints the real installed-app list. Run with
/// `cargo test print_real_inventory -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_real_inventory() {
    use crate::apps::inventory::read_installed_apps;
    use crate::apps::usage::{read_userassist, running_exes, running_in_dir};
    use crate::rules::paths::PathResolver;
    let usage = read_userassist();
    let running = running_exes();
    let apps = read_installed_apps(&PathResolver::for_system());
    println!("{} apps", apps.len());
    for a in &apps {
        let last = usage.last_used(
            a.install_dir.as_deref(),
            &crate::apps::leftovers::record_tokens(a),
        );
        let run = a
            .install_dir
            .as_deref()
            .map(|d| running_in_dir(d, &running))
            .unwrap_or_default();
        println!(
            "{:<45} | {:?}/{:?} | {:?} | dir={:?} | est={:?} | last={:?} | run={:?}",
            a.name, a.kind, a.safety, a.method, a.install_dir, a.estimated_bytes, last, run
        );
    }
}

#[test]
#[ignore]
fn print_userassist_raw() {
    use crate::apps::usage::{filetime_to_unix_ms, rot13};
    use crate::platform::registry::{Hive, RegKey};
    let root = RegKey::open(
        Hive::CurrentUser,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist",
    )
    .expect("ua");
    let mut rows = Vec::new();
    for g in root.subkey_names() {
        if let Some(c) = root.open_sub(&format!(r"{g}\Count")) {
            for (n, d) in c.values() {
                if d.len() >= 68 {
                    let mut b = [0u8; 8];
                    b.copy_from_slice(&d[60..68]);
                    if let Some(ms) = filetime_to_unix_ms(u64::from_le_bytes(b)) {
                        rows.push((ms, rot13(&n)));
                    }
                }
            }
        }
    }
    rows.sort();
    rows.reverse();
    for (ms, n) in rows.iter().take(60) {
        println!("{ms} {n}");
    }
}
