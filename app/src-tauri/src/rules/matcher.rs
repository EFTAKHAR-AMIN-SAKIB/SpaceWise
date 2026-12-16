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

    pub fn quick_scan_roots(&self, filter_roots: &[String]) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = Vec::new();
        let mut seen: Vec<String> = Vec::new();

        for cr in &self.rules {
            for pp in &cr.path_patterns {
                let candidate = &pp.literal_root;
                if !candidate.exists() {
                    continue;
                }
                let norm = normalize_path(candidate);
                if !filter_roots.is_empty() {
                    let matches_filter = filter_roots.iter().any(|r| {
                        let rn = normalize_path(Path::new(r));
                        norm.starts_with(&rn) || rn.starts_with(&norm)
                    });
                    if !matches_filter {
                        continue;
                    }
                }
                if !seen.contains(&norm) {
                    seen.push(norm);
                    out.push(candidate.clone());
                }
            }
        }
        out
    }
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
