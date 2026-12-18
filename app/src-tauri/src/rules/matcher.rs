use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use globset::{Glob, GlobMatcher};

use crate::rules::model::Rule;
use crate::rules::paths::{normalize_path, PathResolver};

#[derive(Debug, Clone)]
pub struct CompiledPathPattern {
    pub matcher: GlobMatcher,
    pub literal_prefix_len: usize,
    pub literal_root: PathBuf,
}

#[derive(Debug, Clone)]
pub struct CompiledRule {
    pub rule: Rule,
    pub path_patterns: Vec<CompiledPathPattern>,
    pub dir_names_lower: Vec<String>,
    pub file_globs: Vec<GlobMatcher>,
    pub extensions_lower: Vec<String>,
    pub marker_globs: Vec<GlobMatcher>,
    pub inside_names_lower: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CompiledRules {
    pub rules: Vec<CompiledRule>,
    pub dir_name_index: HashMap<String, Vec<usize>>,
}

impl CompiledRules {
    pub fn compile(rules: Vec<Rule>, resolver: &PathResolver) -> Self {
        let mut compiled = Vec::with_capacity(rules.len());
        let mut dir_name_index: HashMap<String, Vec<usize>> = HashMap::new();

        for (idx, rule) in rules.into_iter().enumerate() {
            let mut path_patterns = Vec::new();
            for pat in &rule.match_spec.paths {
                if let Some(expanded) = resolver.expand_pattern(pat) {
                    let slash_pat = expanded.replace('\\', "/");
                    if let Ok(glob) = Glob::new(&slash_pat) {
                        let prefix = literal_prefix(&expanded);
                        path_patterns.push(CompiledPathPattern {
                            matcher: glob.compile_matcher(),
                            literal_prefix_len: prefix.len(),
                            literal_root: PathBuf::from(&prefix),
                        });
                    }
                }
            }

            let dir_names_lower: Vec<String> = rule
                .match_spec
                .dir_names
                .iter()
                .map(|d| d.to_lowercase())
                .collect();
            for d in &dir_names_lower {
                dir_name_index.entry(d.clone()).or_default().push(idx);
            }

            let file_globs: Vec<GlobMatcher> = rule
                .match_spec
                .file_globs
                .iter()
                .filter_map(|g| Glob::new(&g.to_lowercase()).ok())
                .map(|g| g.compile_matcher())
                .collect();

            let extensions_lower: Vec<String> = rule
                .match_spec
                .extensions
                .iter()
                .map(|e| e.trim_start_matches('.').to_lowercase())
                .collect();

            let marker_globs: Vec<GlobMatcher> = rule
                .match_spec
                .requires_marker
                .iter()
                .filter_map(|m| Glob::new(&m.to_lowercase()).ok())
                .map(|g| g.compile_matcher())
                .collect();

            let inside_names_lower: Vec<String> = rule
                .match_spec
                .requires_inside
                .iter()
                .map(|n| n.to_lowercase())
                .collect();

            compiled.push(CompiledRule {
                rule,
                path_patterns,
                dir_names_lower,
                file_globs,
                extensions_lower,
                marker_globs,
                inside_names_lower,
            });
        }

        Self {
            rules: compiled,
            dir_name_index,
        }
    }

    /// Known junk/cache locations to walk in Quick mode, limited to the user's selected roots.
    /// Nested roots are removed so no folder is walked (and counted) twice.
    pub fn quick_scan_roots(&self, filter_roots: &[String]) -> Vec<PathBuf> {
        let filters: Vec<(String, PathBuf)> = filter_roots
            .iter()
            .map(|r| r.trim())
            .filter(|r| !r.is_empty())
            .map(|r| {
                let p = if r.len() == 2 && r.ends_with(':') {
                    PathBuf::from(format!(r"{r}\"))
                } else {
                    PathBuf::from(r)
                };
                (normalize_path(&p), p)
            })
            .collect();

        let mut candidates: Vec<(String, PathBuf)> = Vec::new();
        for cr in &self.rules {
            for pp in &cr.path_patterns {
                let candidate = &pp.literal_root;
                if !candidate.exists() {
                    continue;
                }
                let norm = normalize_path(candidate);
                if filters.is_empty() {
                    candidates.push((norm, candidate.clone()));
                    continue;
                }
                for (fnorm, fpath) in &filters {
                    if is_same_or_under(&norm, fnorm) {
                        candidates.push((norm.clone(), candidate.clone()));
                    } else if is_same_or_under(fnorm, &norm) {
                        // Rule root is an ancestor of the selected folder: never walk outside
                        // what the user selected — walk the selected folder itself.
                        candidates.push((fnorm.clone(), fpath.clone()));
                    }
                }
            }
        }
        dedupe_nested_roots(candidates)
    }
}

fn with_trailing_sep(norm: &str) -> String {
    if norm.ends_with('\\') {
        norm.to_string()
    } else {
        format!(r"{norm}\")
    }
}

/// `norm == root` or `norm` is inside `root` (both normalized, lowercase).
fn is_same_or_under(norm: &str, root: &str) -> bool {
    norm == root || norm.starts_with(&with_trailing_sep(root))
}

/// Keeps only outermost roots: sorted by normalized length, a root is kept only when no kept root
/// equals it or contains it.
pub fn dedupe_nested_roots(mut candidates: Vec<(String, PathBuf)>) -> Vec<PathBuf> {
    candidates.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
    let mut kept: Vec<(String, PathBuf)> = Vec::new();
    for (norm, path) in candidates {
        if kept.iter().any(|(r, _)| is_same_or_under(&norm, r)) {
            continue;
        }
        kept.push((norm, path));
    }
    kept.into_iter().map(|(_, p)| p).collect()
}

fn literal_prefix(expanded: &str) -> String {
    let mut cut = expanded.len();
    for (i, ch) in expanded.char_indices() {
        if matches!(ch, '*' | '?' | '[' | '{') {
            cut = i;
            break;
        }
    }
    let slice = &expanded[..cut];
    let trimmed = if cut < expanded.len() {
        slice
            .rfind('\\')
            .map(|idx| &slice[..idx])
            .unwrap_or(slice)
    } else {
        slice.trim_end_matches('\\')
    };
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        format!(r"{trimmed}\")
    } else {
        trimmed.to_string()
    }
}

pub fn check_requires_marker(dir: &Path, marker_globs: &[GlobMatcher]) -> bool {
    if marker_globs.is_empty() {
        return true;
    }
    let Some(parent) = dir.parent() else {
        return false;
    };
    let Ok(entries) = fs::read_dir(parent) else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if marker_globs.iter().any(|g| g.is_match(&name)) {
            return true;
        }
    }
    false
}

pub fn check_requires_inside(dir: &Path, required_names: &[String]) -> bool {
    if required_names.is_empty() {
        return true;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if required_names.iter().any(|r| r == &name) {
            return true;
        }
    }
    false
}

pub fn check_gitignored(dir: &Path) -> bool {
    let Some(dir_name) = dir.file_name().map(|n| n.to_string_lossy().to_lowercase()) else {
        return false;
    };
    let mut cur = dir.parent();
    for _ in 0..3 {
        let Some(p) = cur else {
            break;
        };
        let gi = p.join(".gitignore");
        if let Ok(content) = fs::read_to_string(&gi) {
            let mut ignored = false;
            for raw_line in content.lines() {
                let line = raw_line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some(neg) = line.strip_prefix('!') {
                    let clean = neg.trim_matches('/').to_lowercase();
                    if clean == dir_name {
                        ignored = false;
                    }
                } else {
                    let clean = line.trim_matches('/').to_lowercase();
                    if clean == dir_name {
                        ignored = true;
                    }
                }
            }
            if ignored {
                return true;
            }
        }
        cur = p.parent();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> (String, PathBuf) {
        (s.to_lowercase(), PathBuf::from(s))
    }

    #[test]
    fn test_dedupe_nested_roots() {
        let out = dedupe_nested_roots(vec![
            c(r"c:\users\me\appdata\local\temp"),
            c(r"c:\users\me\appdata\local"),
            c(r"c:\users\me\appdata\local"),
            c(r"c:\users\me\appdata\localx"),
            c(r"d:\cache"),
            c(r"d:\cache\sub\deeper"),
        ]);
        let got: Vec<String> = out.iter().map(|p| p.to_string_lossy().to_string()).collect();
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(got.contains(&r"c:\users\me\appdata\local".to_string()));
        assert!(got.contains(&r"c:\users\me\appdata\localx".to_string()));
        assert!(got.contains(&r"d:\cache".to_string()));
    }

    #[test]
    fn test_dedupe_drive_root_covers_everything_on_drive() {
        let out = dedupe_nested_roots(vec![c(r"c:\windows\temp"), c(r"c:\"), c(r"e:\x")]);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn test_is_same_or_under_boundaries() {
        assert!(is_same_or_under(r"c:\a\b", r"c:\a"));
        assert!(is_same_or_under(r"c:\a", r"c:\a"));
        assert!(!is_same_or_under(r"c:\ab", r"c:\a"));
        assert!(is_same_or_under(r"c:\a", r"c:\"));
    }
}
