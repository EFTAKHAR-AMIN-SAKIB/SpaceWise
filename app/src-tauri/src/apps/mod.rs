//! "Apps" feature: installed apps, running / last-used info, official uninstall, and
//! leftover cleanup (Recycle Bin only). See `docs/08-apps-uninstaller.md`.

pub mod classify;
pub mod demo;
pub mod icons;
pub mod inspect;
pub mod inventory;
pub mod leftover_clean;
pub mod leftovers;
pub mod measure;
pub mod model;
pub mod png;
pub mod shared_location;
pub mod signature;
pub mod store;
pub mod uninstall;
pub mod usage;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use model::{AppRecord, LeftoverRecord};

/// Per-session memory for the Apps page. The UI only ever sends ids; real paths and
/// commands stay here.
#[derive(Default)]
pub struct AppsState {
    /// Apps from the latest list, by id.
    pub listed: HashMap<String, AppRecord>,
    /// Snapshot of apps whose uninstaller was started (kept after the registry entry is gone).
    pub uninstalling: HashMap<String, AppRecord>,
    /// Leftovers found for an uninstalled app, by app id.
    pub leftovers: HashMap<String, Vec<LeftoverRecord>>,
    /// App icons already read this session ("path|index" → PNG data URL, or None if unreadable).
    pub icon_cache: HashMap<String, Option<String>>,
    /// Cached read-only snapshot of startup entries, services, privacy history, and firewall rules.
    pub inspection_snapshot: Option<inspect::SystemInspectionSnapshot>,
    /// Cached deep app details per session refresh (running state is refreshed on read).
    pub details_cache: HashMap<String, model::AppDetails>,
}
