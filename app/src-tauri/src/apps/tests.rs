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
    // Owner decision: an app's own all-users folder is offered, but only as Not recommended.
    assert_eq!(
        pd.safety,
        Safety::NotRecommended,
        "ProgramData needs the typed override"
    );
    assert!(pd.all_users && pd.lock_reason.is_none());
    assert!(dtos
        .iter()
        .filter(|l| !l.all_users)
        .all(|l| l.safety == Safety::Review));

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

    // Delete everything without the override: the Not-recommended ProgramData folder is skipped.
    let ids: Vec<u32> = found.iter().map(|r| r.dto.id).collect();
    let req = DeleteRequest {
        ids: &ids,
        override_ids: &[],
        sandbox_mode: true,
        sandbox_root: &default_sandbox_root(),
        history_tag: "app-leftover:Demo Notes",
        elevated: false,
    };
    let (res, history) = delete_leftovers(&found, &req, &ctx, &sandbox_remove);
    assert_eq!(
        res.skipped_count, 1,
        "only the ProgramData folder (no override) is skipped: {:?}",
        res.outcomes
    );
    assert_eq!(res.cleaned_count as usize, found.len() - 1);
    assert_eq!(history.len(), found.len());
    assert!(!Path::new(&roaming.path).exists());
    assert!(
        Path::new(&pd.path).exists(),
        "un-confirmed folder must remain"
    );
    assert!(res.outcomes.iter().any(|o| o.id == pd.id
        && o.reason
            .as_deref()
            .is_some_and(|r| r.contains("typed confirmation"))));

    // With the override but a failing removal (no admin rights): the reason explains it.
    let pd_only = [pd.id];
    let req_pd = DeleteRequest {
        ids: &pd_only,
        override_ids: &pd_only,
        ..req
    };
    let deny = |_: &Path| Err::<(), String>("Access is denied.".into());
    let (res_deny, _) = delete_leftovers(&found, &req_pd, &ctx, &deny);
    assert_eq!(res_deny.cleaned_count, 0);
    assert!(res_deny.outcomes[0]
        .reason
        .as_deref()
        .is_some_and(|r| r.contains("administrator")));
    // With the override it is removed.
    let (res_pd, _) = delete_leftovers(&found, &req_pd, &ctx, &sandbox_remove);
    assert_eq!(res_pd.cleaned_count, 1, "{:?}", res_pd.outcomes);
    assert!(!Path::new(&pd.path).exists());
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
            all_users: false,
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

/// Diagnostic (read-only on the system; writes only into the sandbox): which real apps get an
/// icon. Writes `%TEMP%\spacewise-sandbox\icon-check\icons.html` to look at them.
/// `cargo test print_real_icons -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_real_icons() {
    use crate::apps::icons::{icon_data_url, icon_source};
    use crate::apps::inventory::read_installed_apps;
    use crate::rules::paths::PathResolver;
    let apps = read_installed_apps(&PathResolver::for_system());
    let mut html = String::from("<body style='background:#222;color:#eee;font:13px sans-serif'>");
    let mut found = 0;
    for a in &apps {
        let src = icon_source(a);
        let url = src.as_ref().and_then(|(p, i)| icon_data_url(p, *i));
        found += usize::from(url.is_some());
        println!("{:<45} | {} | {:?}", a.name, url.is_some(), src);
        html.push_str(&format!(
            "<div style='display:flex;gap:8px;align-items:center;margin:4px'><img width=36 height=36 src='{}'>{}</div>",
            url.unwrap_or_default(),
            a.name
        ));
    }
    println!("{found} of {} apps have an icon", apps.len());
    let dir = default_sandbox_root().join("icon-check");
    fs::create_dir_all(&dir).expect("dir");
    fs::write(dir.join("icons.html"), html).expect("write");
}

#[test]
fn test_install_date_vs_update_date() {
    use crate::apps::inventory::{parse_install_date, pick_install_dates};
    use crate::apps::model::InstallDateSource as S;
    const DAY: i64 = 86_400_000;
    let first = 20_254 * DAY; // 15 Jun 2025
    let update = 20_805 * DAY; // 18 Dec 2026
    // Chrome-style: the installer record was rewritten by an update.
    let d = pick_install_dates(Some(update), Some(first + 3_600_000), Some(update));
    assert_eq!((d.installed_ms, d.source), (Some(first + 3_600_000), S::FolderCreated));
    assert_eq!(d.updated_ms, Some(update));
    // Same day (time zone differences ignored): the installer record wins, no "updated".
    let d = pick_install_dates(Some(first), Some(first - 20 * 3_600_000), None);
    assert_eq!((d.installed_ms, d.source, d.updated_ms), (Some(first), S::Registry, None));
    // Folder recreated later by an updater: keep the older installer record.
    let d = pick_install_dates(Some(first), Some(update), None);
    assert_eq!((d.installed_ms, d.source), (Some(first), S::Registry));
    assert_eq!(pick_install_dates(None, None, Some(update)).source, S::RegistryModified);
    assert_eq!(pick_install_dates(None, None, None).installed_ms, None);

    assert_eq!(parse_install_date("20250615"), Some(first));
    assert_eq!(parse_install_date("20255509"), None); // seen in the wild (Discord)
    assert_eq!(parse_install_date("20250231"), None);
}

/// Diagnostic (read-only): checks install date source, background activity, permissions, and
/// offline digital signatures across real installed apps on this PC.
/// `cargo test print_real_app_details -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_real_app_details() {
    use crate::apps::inspect::{inspect_app, SystemInspectionSnapshot};
    use crate::apps::inventory::read_installed_apps;
    use crate::apps::usage::running_exes;
    use crate::rules::paths::PathResolver;

    let resolver = PathResolver::for_system();
    let t0 = std::time::Instant::now();
    let mut apps = read_installed_apps(&resolver);
    apps.extend(crate::apps::store::read_store_apps(&resolver));
    let snap = SystemInspectionSnapshot::capture(&resolver);
    let running = running_exes();
    println!(
        "Loaded {} apps + snapshot + running in {:?}",
        apps.len(),
        t0.elapsed()
    );
    let mut with_date = 0usize;
    let mut verified = 0usize;
    let mut with_startup = 0usize;
    let mut with_svc = 0usize;
    let mut with_priv = 0usize;
    let mut with_fw = 0usize;
    for a in &apps {
        let d = inspect_app(a, &snap, &running);
        if a.install_date_ms.is_some() {
            with_date += 1;
        }
        if matches!(d.signature_status, crate::apps::model::SignatureStatus::Verified) {
            verified += 1;
        }
        if !d.startup_items.is_empty() {
            with_startup += 1;
        }
        if !d.services.is_empty() {
            with_svc += 1;
        }
        if !d.privacy_access.is_empty() {
            with_priv += 1;
        }
        if d.firewall.inbound_allow_count > 0 || d.firewall.outbound_allow_count > 0 {
            with_fw += 1;
        }
        {
            let day = |ms: Option<i64>| ms.map(|m| m / 86_400_000);
            println!(
                "  {} | day={:?} ({:?}) upd={:?} exe={:?} | sig={:?} ({:?}) | run={} | startup={} | svc={} | priv={:?} | fw=in:{}/out:{}",
                a.name,
                day(a.install_date_ms),
                a.install_date_source,
                day(a.updated_ms),
                d.main_exe,
                d.signature_status,
                d.signature_signer,
                d.running_processes.len(),
                d.startup_items.len(),
                d.services.len(),
                d.privacy_access
                    .iter()
                    .map(|p| p.capability)
                    .collect::<Vec<_>>(),
                d.firewall.inbound_allow_count,
                d.firewall.outbound_allow_count
            );
        }
    }
    println!(
        "Summary ({} apps): date={with_date}, verified_sig={verified}, startup={with_startup}, services={with_svc}, privacy={with_priv}, firewall={with_fw}, total_elapsed={:?}",
        apps.len(),
        t0.elapsed()
    );
}
