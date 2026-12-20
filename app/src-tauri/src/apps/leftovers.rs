//! Finds (read-only) the folders an uninstalled app left behind. Removal: `leftover_clean.rs`.
//!
//! Matching is deliberately strict: a folder only counts when its whole name equals the app's
//! name or install-folder name (never a partial match), it sits in a well-known app-data
//! location, and no other installed app claims it. Every candidate still goes through the
//! HardGuard and the cleanup rules. Program Files / ProgramData leftovers are Not recommended at
//! best (owner decision) — see `shared_location.rs`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::apps::classify::{
    app_tokens, is_specific_token, is_version_like, normalize_token, publisher_token,
};
use crate::apps::measure::measure_path;
use crate::apps::model::{
    AppLeftover, AppRecord, LeftoverConfidence, LeftoverKind, LeftoverRecord,
};
use crate::apps::shared_location::all_users_leftover_allowed;
use crate::apps::usage::{is_inside, RunningExe};
use crate::cleaner::preflight::stricter_safety;
use crate::models::Safety;
use crate::platform::windows::is_dir_reparse_point;
use crate::rules::classify::Classifier;
use crate::rules::paths::{normalize_path, PathResolver};

pub struct LeftoverContext<'a> {
    pub resolver: &'a PathResolver,
    pub classifier: &'a Classifier,
    /// Apps that are still installed (the uninstalled app is NOT in this list).
    pub other_apps: &'a [AppRecord],
    pub running: &'a [RunningExe],
}

/// Tokens that identify an app's folders.
struct AppMatcher {
    strong: Vec<String>,
    weak: Vec<String>,
    publisher: Option<String>,
}

impl AppMatcher {
    fn for_app(app: &AppRecord) -> Self {
        let leaf = app.install_dir.as_deref().and_then(install_leaf);
        let (strong, weak) = app_tokens(&app.name, app.publisher.as_deref(), leaf.as_deref());
        Self {
            strong,
            weak,
            publisher: app.publisher.as_deref().and_then(publisher_token),
        }
    }

    fn confidence(
        &self,
        token: &str,
        strong: LeftoverConfidence,
        weak: LeftoverConfidence,
    ) -> Option<LeftoverConfidence> {
        if self.strong.iter().any(|t| t == token) {
            Some(strong)
        } else if self.weak.iter().any(|t| t == token) {
            Some(weak)
        } else {
            None
        }
    }

    fn all_tokens(&self) -> impl Iterator<Item = &String> {
        self.strong.iter().chain(self.weak.iter())
    }
}

/// The meaningful folder name of an install dir: skips "Application", "bin", "1.2.3"…
/// ("C:\Program Files\Google\Chrome\Application" → "Chrome").
pub fn install_leaf(dir: &Path) -> Option<String> {
    let mut cur = Some(dir);
    for _ in 0..3 {
        let p = cur?;
        let name = p.file_name()?.to_string_lossy().to_string();
        if !is_version_like(&name) && is_specific_token(&normalize_token(&name)) {
            return Some(name);
        }
        cur = p.parent();
    }
    None
}

#[derive(Clone, Copy)]
enum Match {
    /// Folders whose name is the app's name (optionally `<Publisher>\<App>`).
    Folders { publisher: bool },
    /// Shortcut files `<App>.lnk` (and folders, for Start-menu groups).
    Shortcuts { folders: bool },
    /// Hidden profile folders like `.appname`.
    DotFolders,
}

struct SearchRoot {
    path: PathBuf,
    kind: LeftoverKind,
    how: Match,
    strong: LeftoverConfidence,
    weak: LeftoverConfidence,
}

fn search_roots(r: &PathResolver) -> Vec<SearchRoot> {
    use LeftoverConfidence::{High, Low, Medium};
    let p = |s: &str| PathBuf::from(s);
    let folders = Match::Folders { publisher: true };
    vec![
        SearchRoot {
            path: p(&r.appdata),
            kind: LeftoverKind::AppData,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&r.local_appdata),
            kind: LeftoverKind::LocalAppData,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&format!(r"{}\appdata\locallow", r.user_profile)),
            kind: LeftoverKind::LocalLow,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&format!(r"{}\programs", r.local_appdata)),
            kind: LeftoverKind::InstallFolder,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&r.program_data),
            kind: LeftoverKind::ProgramData,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&r.program_files),
            kind: LeftoverKind::ProgramFiles,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&r.program_files_x86),
            kind: LeftoverKind::ProgramFiles,
            how: folders,
            strong: High,
            weak: Medium,
        },
        SearchRoot {
            path: p(&format!(
                r"{}\microsoft\windows\start menu\programs",
                r.appdata
            )),
            kind: LeftoverKind::StartMenu,
            how: Match::Shortcuts { folders: true },
            strong: Medium,
            weak: Medium,
        },
        SearchRoot {
            path: p(&format!(
                r"{}\microsoft\windows\start menu\programs",
                r.program_data
            )),
            kind: LeftoverKind::StartMenu,
            how: Match::Shortcuts { folders: true },
            strong: Medium,
            weak: Medium,
        },
        SearchRoot {
            path: p(&r.desktop),
            kind: LeftoverKind::Desktop,
            how: Match::Shortcuts { folders: false },
            strong: Medium,
            weak: Low,
        },
        SearchRoot {
            path: p(&r.documents),
            kind: LeftoverKind::Documents,
            how: Match::Folders { publisher: false },
            strong: Low,
            weak: Low,
        },
        SearchRoot {
            path: p(&r.user_profile),
            kind: LeftoverKind::ProfileFolder,
            how: Match::DotFolders,
            strong: Low,
            weak: Low,
        },
    ]
}

struct Candidate {
    path: PathBuf,
    kind: LeftoverKind,
    is_dir: bool,
    confidence: LeftoverConfidence,
    /// Normalized name that matched (checked against other apps' tokens).
    token: String,
}

fn list_dir(path: &Path) -> Vec<(String, PathBuf, bool)> {
    let Ok(rd) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    rd.flatten()
        .filter_map(|e| {
            let ft = e.file_type().ok()?;
            Some((
                e.file_name().to_string_lossy().to_string(),
                e.path(),
                ft.is_dir(),
            ))
        })
        .collect()
}

fn collect_candidates(app: &AppRecord, m: &AppMatcher, resolver: &PathResolver) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();

    if let Some(dir) = &app.install_dir {
        if dir.exists() {
            out.push(Candidate {
                path: dir.clone(),
                kind: LeftoverKind::InstallFolder,
                is_dir: dir.is_dir(),
                confidence: LeftoverConfidence::High,
                token: dir
                    .file_name()
                    .map(|n| normalize_token(&n.to_string_lossy()))
                    .unwrap_or_default(),
            });
        }
    }

    for root in search_roots(resolver) {
        for (name, path, is_dir) in list_dir(&root.path) {
            match root.how {
                Match::Folders { publisher } => {
                    if !is_dir {
                        continue;
                    }
                    let token = normalize_token(&name);
                    if let Some(conf) = m.confidence(&token, root.strong, root.weak) {
                        out.push(Candidate {
                            path,
                            kind: root.kind,
                            is_dir,
                            confidence: conf,
                            token,
                        });
                    } else if publisher && m.publisher.as_deref() == Some(token.as_str()) {
                        for (sub_name, sub_path, sub_dir) in list_dir(&path) {
                            let sub_token = normalize_token(&sub_name);
                            if !sub_dir {
                                continue;
                            }
                            if let Some(conf) = m.confidence(&sub_token, root.strong, root.weak) {
                                out.push(Candidate {
                                    path: sub_path,
                                    kind: root.kind,
                                    is_dir: true,
                                    confidence: conf,
                                    token: sub_token,
                                });
                            }
                        }
                    }
                }
                Match::Shortcuts { folders } => {
                    let lower = name.to_lowercase();
                    let (stem, ok) = match lower.strip_suffix(".lnk") {
                        Some(s) if !is_dir => (s.to_string(), true),
                        _ => (lower.clone(), is_dir && folders),
                    };
                    if !ok {
                        continue;
                    }
                    let token = normalize_token(&stem);
                    if let Some(conf) = m.confidence(&token, root.strong, root.weak) {
                        out.push(Candidate {
                            path,
                            kind: root.kind,
                            is_dir,
                            confidence: conf,
                            token,
                        });
                    }
                }
                Match::DotFolders => {
                    let Some(rest) = name.strip_prefix('.') else {
                        continue;
                    };
                    if !is_dir {
                        continue;
                    }
                    let token = normalize_token(rest);
                    if let Some(conf) = m.confidence(&token, root.strong, root.weak) {
                        out.push(Candidate {
                            path,
                            kind: root.kind,
                            is_dir,
                            confidence: conf,
                            token,
                        });
                    }
                }
            }
        }
    }
    out
}

/// True when another installed app plausibly owns this path.
pub(crate) fn claimed_by_other(
    path_norm: &str,
    token: &str,
    others: &[(Vec<String>, Option<String>)],
) -> bool {
    others.iter().any(|(tokens, dir)| {
        tokens.iter().any(|t| t == token)
            || dir
                .as_deref()
                .is_some_and(|d| is_inside(path_norm, d) || is_inside(d, path_norm))
    })
}

pub(crate) fn other_app_claims(others: &[AppRecord]) -> Vec<(Vec<String>, Option<String>)> {
    others
        .iter()
        .map(|o| {
            let m = AppMatcher::for_app(o);
            (
                m.all_tokens().cloned().collect(),
                o.install_dir.as_deref().map(normalize_path),
            )
        })
        .collect()
}

fn mtime_ms(path: &Path) -> i64 {
    std::fs::symlink_metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as i64)
}

pub(crate) struct PathSafety {
    pub safety: Safety,
    pub lock_reason: Option<String>,
    /// Relaxed from the guard's Program Files / ProgramData lock (see `shared_location.rs`).
    pub all_users: bool,
}

/// Current safety of a path: at least Review, stricter if the guard or rules say so. The only
/// relaxation is an app's own all-users folder, which becomes Not recommended (never Review).
pub(crate) fn current_safety(path: &Path, is_dir: bool, ctx: &LeftoverContext<'_>) -> PathSafety {
    let reparse = is_dir && is_dir_reparse_point(path);
    if let Some(reason) = ctx.classifier.guard().is_locked(path, reparse) {
        let all_users = all_users_leftover_allowed(&normalize_path(path), reason, ctx.resolver);
        return PathSafety {
            safety: if all_users {
                Safety::NotRecommended
            } else {
                Safety::Locked
            },
            lock_reason: (!all_users).then(|| reason.to_string()),
            all_users,
        };
    }
    let res = ctx
        .classifier
        .classify_path(path, is_dir, mtime_ms(path), reparse, false);
    PathSafety {
        safety: stricter_safety(Safety::Review, res.safety),
        lock_reason: None,
        all_users: false,
    }
}

/// Finds what `app` left behind. Read-only.
pub fn find_leftovers(app: &AppRecord, ctx: &LeftoverContext<'_>) -> Vec<LeftoverRecord> {
    let matcher = AppMatcher::for_app(app);
    let others = other_app_claims(ctx.other_apps);
    let mut candidates = collect_candidates(app, &matcher, ctx.resolver);

    // Shorter paths first so nested duplicates can be dropped.
    candidates.sort_by_key(|c| c.path.as_os_str().len());
    let mut kept: Vec<(Candidate, String)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for c in candidates {
        let norm = normalize_path(&c.path);
        if !seen.insert(norm.clone()) || kept.iter().any(|(_, k)| is_inside(&norm, k)) {
            continue;
        }
        if claimed_by_other(&norm, &c.token, &others) {
            continue;
        }
        kept.push((c, norm));
    }

    kept.into_iter()
        .enumerate()
        .map(|(idx, (c, norm))| {
            let ps = current_safety(&c.path, c.is_dir, ctx);
            let size = measure_path(&c.path).bytes;
            let in_use = ctx.running.iter().any(|r| is_inside(&r.path_norm, &norm));
            let name = c
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            LeftoverRecord {
                dto: AppLeftover {
                    id: idx as u32,
                    path: c.path.to_string_lossy().to_string(),
                    name,
                    kind: c.kind,
                    is_dir: c.is_dir,
                    size_bytes: size,
                    confidence: c.confidence,
                    safety: ps.safety,
                    lock_reason: ps.lock_reason,
                    in_use,
                    all_users: ps.all_users,
                },
                path: c.path,
            }
        })
        .collect()
}

/// Every name token that identifies `app` (used to match shortcut launches to it).
pub fn record_tokens(app: &AppRecord) -> Vec<String> {
    AppMatcher::for_app(app).all_tokens().cloned().collect()
}
