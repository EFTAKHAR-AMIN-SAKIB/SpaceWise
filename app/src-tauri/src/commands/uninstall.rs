//! Tauri commands for the uninstall flow: start the official uninstaller, watch for it to
//! finish, find leftovers, and move chosen leftovers to the Recycle Bin.

use tauri::State;

use crate::apps::demo::{self, demo_is_installed, demo_resolver};
use crate::apps::inventory::{entry_exists, read_installed_apps, read_one};
use crate::apps::leftover_clean::{delete_leftovers, recycle, DeleteRequest};
use crate::apps::leftovers::{find_leftovers, LeftoverContext};
use crate::apps::model::{AppLeftover, AppRecord, AppSource, LeftoverCleanResult, UninstallMethod};
use crate::apps::uninstall::{build_uninstall_command, launch_uninstaller};
use crate::apps::usage::{running_exes, running_in_dir, RunningExe};
use crate::commands::apps::{apps_lock, listed_record};
use crate::commands::run_blocking;
use crate::error::AppError;
use crate::models::Safety;
use crate::rules::classify::Classifier;
use crate::rules::loader::load_default_rules;
use crate::rules::paths::PathResolver;
use crate::sandbox::default_sandbox_root;
use crate::state::AppState;

const SANDBOX_BLOCK: &str = "Sandbox mode is on (test build): SpaceWise will not uninstall real apps. Use the \"Demo Notes\" app to try the full flow.";

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Starts the app's official uninstaller (or the simulated demo uninstall in sandbox mode).
/// `confirmed` must be true for Not-recommended apps (typed confirmation in the UI).
#[tauri::command]
pub async fn start_uninstall(
    state: State<'_, AppState>,
    app_id: String,
    confirmed: bool,
) -> Result<UninstallMethod, AppError> {
    let rec = listed_record(&state, &app_id)?;
    let sandbox = state.sandbox_mode;

    if rec.is_demo() {
        if !sandbox {
            return Err(AppError::InvalidInput(
                "The demo app only exists in sandbox mode.".into(),
            ));
        }
        run_blocking(demo::simulate_uninstall).await?;
        let mut apps = apps_lock(&state)?;
        apps.leftovers.remove(&app_id);
        apps.uninstalling.insert(app_id, rec);
        return Ok(UninstallMethod::Demo);
    }
    if rec.store_family().is_some() {
        return Err(AppError::InvalidInput(
            "Microsoft Store apps are removed in Windows Settings → Apps.".into(),
        ));
    }
    if sandbox {
        return Err(AppError::InvalidInput(SANDBOX_BLOCK.into()));
    }
    let AppSource::Registry { hive, key_name } = rec.source.clone() else {
        return Err(AppError::InvalidInput("Unknown app source.".into()));
    };

    let fresh = run_blocking(move || {
        let resolver = PathResolver::for_system();
        let Some(fresh) = read_one(hive, &key_name, &resolver) else {
            return Ok(None); // Already gone: go straight to the leftovers step.
        };
        if fresh.safety == Safety::Locked {
            return Err(AppError::InvalidInput(
                "SpaceWise cannot uninstall this app.".into(),
            ));
        }
        if fresh.safety == Safety::NotRecommended && !confirmed {
            return Err(AppError::InvalidInput(
                "This app needs your typed confirmation first.".into(),
            ));
        }
        if let Some(dir) = fresh.install_dir.as_deref() {
            let running = running_in_dir(dir, &running_exes());
            if !running.is_empty() {
                return Err(AppError::InvalidInput(format!(
                    "{} is running ({}). Close it first, then try again.",
                    fresh.name,
                    running.join(", ")
                )));
            }
        }
        let (exe, args) = build_uninstall_command(&fresh, std::path::Path::new(&resolver.windir))?;
        tracing::info!(app = %fresh.name, exe = %exe.display(), "Starting official uninstaller");
        launch_uninstaller(&exe, &args)?;
        Ok(Some(fresh))
    })
    .await?;

    let method = fresh.as_ref().map_or(rec.method, |f| f.method);
    let mut apps = apps_lock(&state)?;
    apps.leftovers.remove(&app_id);
    apps.uninstalling.insert(app_id, fresh.unwrap_or(rec));
    Ok(method)
}

fn uninstalling_record(state: &AppState, app_id: &str) -> Result<AppRecord, AppError> {
    apps_lock(state)?
        .uninstalling
        .get(app_id)
        .cloned()
        .ok_or_else(|| AppError::InvalidInput("Start the uninstall first.".into()))
}

fn still_installed(rec: &AppRecord) -> bool {
    match &rec.source {
        AppSource::Demo => demo_is_installed(),
        AppSource::Registry { hive, key_name } => entry_exists(*hive, key_name),
        AppSource::Store { .. } => true, // Never uninstalled by SpaceWise.
    }
}

/// True while Windows still lists the app (the uninstaller is running or was cancelled).
#[tauri::command]
pub async fn get_uninstall_status(
    state: State<'_, AppState>,
    app_id: String,
) -> Result<bool, AppError> {
    let rec = uninstalling_record(&state, &app_id)?;
    run_blocking(move || Ok(still_installed(&rec))).await
}

struct Ctx {
    resolver: PathResolver,
    classifier: Classifier,
    others: Vec<AppRecord>,
    running: Vec<RunningExe>,
}

fn build_ctx(rec: &AppRecord) -> Result<Ctx, AppError> {
    let resolver = if rec.is_demo() {
        demo_resolver()
    } else {
        PathResolver::for_system()
    };
    let classifier = Classifier::new(resolver.clone(), load_default_rules()?);
    let others: Vec<AppRecord> = read_installed_apps(&PathResolver::for_system())
        .into_iter()
        .filter(|o| o.id != rec.id)
        .collect();
    Ok(Ctx {
        resolver,
        classifier,
        others,
        running: running_exes(),
    })
}

/// Looks for what the uninstalled app left behind (read-only).
#[tauri::command]
pub async fn find_app_leftovers(
    state: State<'_, AppState>,
    app_id: String,
) -> Result<Vec<AppLeftover>, AppError> {
    let rec = uninstalling_record(&state, &app_id)?;
    let found = run_blocking(move || {
        if still_installed(&rec) {
            return Err(AppError::InvalidInput(
                "Windows still lists this app as installed, so its files are not leftovers yet."
                    .into(),
            ));
        }
        let c = build_ctx(&rec)?;
        let ctx = LeftoverContext {
            resolver: &c.resolver,
            classifier: &c.classifier,
            other_apps: &c.others,
            running: &c.running,
        };
        Ok(find_leftovers(&rec, &ctx))
    })
    .await?;
    let dtos = found.iter().map(|r| r.dto.clone()).collect();
    apps_lock(&state)?.leftovers.insert(app_id, found);
    Ok(dtos)
}

/// Moves the chosen leftovers to the Recycle Bin (never permanent) after re-checking everything.
#[tauri::command]
pub async fn delete_app_leftovers(
    state: State<'_, AppState>,
    app_id: String,
    leftover_ids: Vec<u32>,
    override_ids: Vec<u32>,
) -> Result<LeftoverCleanResult, AppError> {
    let rec = uninstalling_record(&state, &app_id)?;
    let records = apps_lock(&state)?
        .leftovers
        .get(&app_id)
        .cloned()
        .ok_or_else(|| AppError::InvalidInput("Look for leftovers first.".into()))?;
    let sandbox = state.sandbox_mode;

    let (result, history) = run_blocking(move || {
        if still_installed(&rec) {
            return Err(AppError::InvalidInput(
                "Windows still lists this app as installed.".into(),
            ));
        }
        let c = build_ctx(&rec)?;
        let ctx = LeftoverContext {
            resolver: &c.resolver,
            classifier: &c.classifier,
            other_apps: &c.others,
            running: &c.running,
        };
        let tag = format!("app-leftover:{}", rec.name);
        let sandbox_root = default_sandbox_root();
        let req = DeleteRequest {
            ids: &leftover_ids,
            override_ids: &override_ids,
            sandbox_mode: sandbox,
            sandbox_root: &sandbox_root,
            history_tag: &tag,
            elevated: crate::platform::windows::is_elevated(),
        };
        Ok(delete_leftovers(&records, &req, &ctx, &recycle))
    })
    .await?;

    if !history.is_empty() {
        let run_id = uuid::Uuid::new_v4().to_string();
        let db = state
            .db
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        if let Err(e) = db.record_history_run(&run_id, now_ms(), &history) {
            tracing::warn!("Could not record leftover clean history: {e}");
        }
    }

    let cleaned: std::collections::HashSet<u32> = result
        .outcomes
        .iter()
        .filter(|o| o.status == "cleaned")
        .map(|o| o.id)
        .collect();
    if let Some(list) = apps_lock(&state)?.leftovers.get_mut(&app_id) {
        list.retain(|r| !cleaned.contains(&r.dto.id));
    }
    Ok(result)
}
