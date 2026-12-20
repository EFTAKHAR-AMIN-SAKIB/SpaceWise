//! Owner decision (Phase 12): leftovers of an app the user just uninstalled may be removed from the
//! all-users folders (Program Files, ProgramData, the all-users Start Menu) — but only as
//! **Not recommended** (red warning + typed `DELETE`, Recycle Bin only), never as Review.
//!
//! The HardGuard is NOT changed: it still locks these folders for every other SpaceWise feature.
//! This exception is applied only by the Apps leftover finder/cleaner, and only when ALL hold:
//! - the guard's lock reason is exactly its Program Files / ProgramData rule (any other reason —
//!   reparse point, Windows folder, SpaceWise itself… — keeps the item Locked);
//! - the path is the app's own folder one or two levels deep (`Program Files\App`,
//!   `Program Files\Publisher\App`, `ProgramData\App`) or one entry in the all-users Start Menu;
//! - no part of that relative path is a shared Windows / Microsoft folder (denylist below);
//! - it is not inside / around SpaceWise's own install folder.
//!
//! The callers additionally require an exact name match, no claim by another installed app and
//! no running program inside — see `leftovers.rs` / `leftover_clean.rs`.

use crate::apps::usage::is_inside;
use crate::rules::paths::PathResolver;

/// Guard reasons this exception may relax. If the guard wording ever changes, the exception simply
/// stops applying (items stay Locked) — the unit test below catches that.
const RELAXABLE_GUARD_REASONS: &[&str] = &[
    "Installed applications folder (Program Files).",
    "System ProgramData folder.",
];

/// Names that are never an app's own folder (compared lowercase). Anything starting with
/// "windows" or "microsoft" is refused as well.
const SHARED_FOLDERS: &[&str] = &[
    "common files",
    "modifiablewindowsapps",
    "internet explorer",
    "reference assemblies",
    "msbuild",
    "dotnet",
    "uninstall information",
    "iis",
    "iis express",
    "package cache",
    "packages",
    "ssh",
    "usoshared",
    "usoprivate",
    "softwaredistribution",
    "application data",
    "desktop",
    "documents",
    "start menu",
    "templates",
    "favorites",
    "accessibility",
    "accessories",
    "administrative tools",
    "maintenance",
    "startup",
    "system tools",
];

fn is_shared_folder(segment: &str) -> bool {
    let s = segment.trim();
    s.is_empty()
        || s.starts_with("windows")
        || s.starts_with("microsoft")
        || s.starts_with("regid.")
        || s.starts_with('$')
        || SHARED_FOLDERS.contains(&s)
}

/// `norm` relative to `root` (both normalized lowercase), split into segments.
fn segments_under<'a>(norm: &'a str, root: &str) -> Option<Vec<&'a str>> {
    if root.is_empty() {
        return None;
    }
    let rest = norm.strip_prefix(root)?.strip_prefix('\\')?;
    if rest.is_empty() {
        return None;
    }
    Some(rest.split('\\').collect())
}

fn app_folder_ok(segs: &[&str], max_depth: usize) -> bool {
    !segs.is_empty() && segs.len() <= max_depth && !segs.iter().any(|s| is_shared_folder(s))
}

/// True when the guard reason may be relaxed to Not recommended for this app leftover.
/// `norm` must be a normalized path (see `rules::paths::normalize_path`).
pub(crate) fn all_users_leftover_allowed(norm: &str, guard_reason: &str, r: &PathResolver) -> bool {
    if !RELAXABLE_GUARD_REASONS.contains(&guard_reason) {
        return false;
    }
    if let Some(own) = r.self_install_dir.as_deref() {
        if is_inside(norm, own) || is_inside(own, norm) {
            return false;
        }
    }

    let start_menu = format!(r"{}\microsoft\windows\start menu\programs", r.program_data);
    if let Some(segs) = segments_under(norm, &start_menu) {
        let name = segs[0].strip_suffix(".lnk").unwrap_or(segs[0]);
        return segs.len() == 1 && !is_shared_folder(name);
    }
    for root in [&r.program_files, &r.program_files_x86, &r.program_data] {
        if let Some(segs) = segments_under(norm, root) {
            return app_folder_ok(&segs, 2);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::guard::HardGuard;
    use crate::rules::paths::normalize_path;
    use std::path::Path;

    fn resolver() -> PathResolver {
        let mut r = PathResolver::for_sandbox(Path::new(r"C:\sbx"));
        r.program_files = r"c:\program files".into();
        r.program_files_x86 = r"c:\program files (x86)".into();
        r.program_data = r"c:\programdata".into();
        r.self_install_dir = Some(r"c:\program files\spacewise".into());
        r
    }

    /// Runs the real guard first, exactly like `leftovers::current_safety`.
    fn allowed(p: &str) -> bool {
        let r = resolver();
        let guard = HardGuard::new(r.clone());
        let norm = normalize_path(Path::new(p));
        match guard.is_locked(Path::new(p), false) {
            Some(reason) => all_users_leftover_allowed(&norm, reason, &r),
            None => false,
        }
    }

    #[test]
    fn test_app_folders_in_all_users_locations_are_allowed() {
        for p in [
            r"C:\Program Files\Demo Notes",
            r"C:\Program Files (x86)\Acme\Demo Notes",
            r"C:\ProgramData\Demo Notes",
            r"C:\ProgramData\Acme\Demo Notes",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Demo Notes",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Demo Notes.lnk",
        ] {
            assert!(allowed(p), "should be allowed: {p}");
        }
    }

    #[test]
    fn test_system_and_shared_folders_stay_locked() {
        for p in [
            r"C:\Program Files",
            r"C:\ProgramData",
            r"C:\Program Files\Common Files",
            r"C:\Program Files\Common Files\Acme",
            r"C:\Program Files\WindowsApps\Foo",
            r"C:\Program Files\Windows Defender",
            r"C:\Program Files (x86)\Microsoft\Edge",
            r"C:\Program Files\Acme\Demo Notes\bin",
            r"C:\ProgramData\Microsoft\Windows\Start Menu",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Startup",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Windows PowerShell",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Acme\Demo Notes.lnk",
            r"C:\ProgramData\Package Cache\{1234}",
            r"C:\ProgramData\regid.1991-06.com.microsoft",
            r"C:\Program Files\SpaceWise",
            r"C:\Program Files\SpaceWise\data",
            r"C:\Windows\System32",
        ] {
            assert!(!allowed(p), "must stay locked: {p}");
        }
    }

    #[test]
    fn test_other_guard_reasons_are_never_relaxed() {
        let r = resolver();
        let norm = r"c:\program files\demo notes";
        assert!(!all_users_leftover_allowed(
            norm,
            "Reparse point or junction — SpaceWise skips these for safety.",
            &r
        ));
        assert!(!all_users_leftover_allowed(
            norm,
            "Windows system folder — needed for Windows to run.",
            &r
        ));
    }
}
