use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::{Category, Safety};
use crate::rules::guard::HardGuard;
use crate::rules::matcher::{
    check_gitignored, check_requires_inside, check_requires_marker, CompiledRule, CompiledRules,
};
use crate::rules::model::{Rule, RuleTarget};
use crate::rules::paths::{normalize_path, PathResolver};

#[derive(Debug, Clone)]
pub struct ClassificationResult {
    pub safety: Safety,
    pub category: Option<Category>,
    pub rule_id: Option<String>,
    pub target: RuleTarget,
    pub overrides_ancestor: bool,
}

pub struct Classifier {
    guard: HardGuard,
    compiled: CompiledRules,
}

impl Classifier {
    pub fn new(resolver: PathResolver, rules: Vec<Rule>) -> Self {
        let guard = HardGuard::new(resolver.clone());
        let compiled = CompiledRules::compile(rules, &resolver);
        Self { guard, compiled }
    }

    pub fn guard(&self) -> &HardGuard {
        &self.guard
    }

    pub fn rules(&self) -> &[CompiledRule] {
        &self.compiled.rules
    }

    pub fn quick_scan_roots(&self, filter_roots: &[String]) -> Vec<std::path::PathBuf> {
        self.compiled.quick_scan_roots(filter_roots)
    }

    pub fn classify_path(
        &self,
        path: &Path,
        is_dir: bool,
        modified_ms: i64,
        is_reparse_point: bool,
        ancestor_not_rec: bool,
    ) -> ClassificationResult {
        if self.guard.is_locked(path, is_reparse_point).is_some() {
            return ClassificationResult {
                safety: Safety::Locked,
                category: None,
                rule_id: None,
                target: RuleTarget::SelfTarget,
                overrides_ancestor: false,
            };
        }

        let norm = normalize_path(path);
        let slash_norm = norm.replace('\\', "/");
        let slash_parent = path
            .parent()
            .map(|p| normalize_path(p).replace('\\', "/"))
            .unwrap_or_default();
        let name_lower = path
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let ext_lower = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        let mut best: Option<(usize, u8, &CompiledRule)> = None;

        for cr in &self.compiled.rules {
            if let Some(specificity) = match_rule(
                cr,
                path,
                &slash_norm,
                &slash_parent,
                &name_lower,
                &ext_lower,
                is_dir,
                modified_ms,
                now_ms,
            ) {
                let safety = cr
                    .rule
                    .safety
                    .to_safety()
                    .unwrap_or(Safety::Review);
                let strictness = safety_strictness(safety);
                let replace = match best {
                    None => true,
                    Some((best_spec, best_strict, _)) => {
                        specificity > best_spec
                            || (specificity == best_spec && strictness > best_strict)
                    }
                };
                if replace {
                    best = Some((specificity, strictness, cr));
                }
            }
        }

        if let Some((_, _, winner)) = best {
            let mut safety = winner.rule.safety.to_safety().unwrap_or(Safety::Review);
            if ancestor_not_rec
                && safety_strictness(safety) < safety_strictness(Safety::NotRecommended)
                && !winner.rule.overrides_ancestor
            {
                safety = Safety::NotRecommended;
            }
            return ClassificationResult {
                safety,
                category: Some(Category::from(winner.rule.category)),
                rule_id: Some(winner.rule.id.clone()),
                target: winner.rule.target,
                overrides_ancestor: winner.rule.overrides_ancestor,
            };
        }

        // Location default: never Safe by default ("Unknown = Review")
        ClassificationResult {
            safety: if ancestor_not_rec {
                Safety::NotRecommended
            } else {
                Safety::Review
            },
            category: None,
            rule_id: None,
            target: RuleTarget::SelfTarget,
            overrides_ancestor: false,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn match_rule(
    cr: &CompiledRule,
    path: &Path,
    slash_norm: &str,
    slash_parent: &str,
    name_lower: &str,
    ext_lower: &str,
    is_dir: bool,
    modified_ms: i64,
    now_ms: i64,
) -> Option<usize> {
    if cr.rule.match_spec.special.is_some() {
        return None;
    }

    // Age check (min_age_days applies to candidate files or directories)
    if cr.rule.match_spec.min_age_days > 0 && modified_ms > 0 {
        let age_ms = now_ms.saturating_sub(modified_ms);
        let min_ms = (cr.rule.match_spec.min_age_days as i64) * 86_400_000;
        if age_ms < min_ms {
            return None;
        }
    }

    // 1. Directory-name rules (e.g. node_modules, .venv, .git, target)
    if !cr.dir_names_lower.is_empty() && is_dir && cr.dir_names_lower.iter().any(|d| d == name_lower) {
        if !check_requires_marker(path, &cr.marker_globs) {
            return None;
        }
        if !check_requires_inside(path, &cr.inside_names_lower) {
            return None;
        }
        if cr.rule.match_spec.requires_gitignored && !check_gitignored(path) {
            return None;
        }
        return Some(1_000 + slash_norm.len());
    }

    // 2. Path-based rules
    if !cr.path_patterns.is_empty() {
        let has_file_filter = !cr.file_globs.is_empty() || !cr.extensions_lower.is_empty();

        // Check direct path match or parent-contents match
        let mut matched_len: Option<usize> = None;

        if has_file_filter {
            if !is_dir {
                let file_ok = (!cr.file_globs.is_empty()
                    && cr.file_globs.iter().any(|g| g.is_match(name_lower)))
                    || (!cr.extensions_lower.is_empty()
                        && cr.extensions_lower.iter().any(|e| e == ext_lower));

                if file_ok {
                    for pp in &cr.path_patterns {
                        if pp.matcher.is_match(slash_norm) || pp.matcher.is_match(slash_parent) {
                            matched_len = Some(
                                matched_len
                                    .unwrap_or(0)
                                    .max(pp.literal_prefix_len + 100),
                            );
                        }
                    }
                }
            }
        } else {
            match cr.rule.target {
                RuleTarget::SelfTarget => {
                    for pp in &cr.path_patterns {
                        if pp.matcher.is_match(slash_norm) {
                            matched_len = Some(matched_len.unwrap_or(0).max(pp.literal_prefix_len));
                        }
                    }
                }
                RuleTarget::Contents => {
                    for pp in &cr.path_patterns {
                        if pp.matcher.is_match(slash_parent) {
                            matched_len =
                                Some(matched_len.unwrap_or(0).max(pp.literal_prefix_len + 10));
                        }
                    }
                }
            }
        }

        if let Some(len) = matched_len {
            return Some(len);
        }
        return None;
    }

    // 3. Global file_globs or extensions (when paths is empty)
    if !is_dir {
        if !cr.file_globs.is_empty() && cr.file_globs.iter().any(|g| g.is_match(name_lower)) {
            return Some(500 + name_lower.len());
        }
        if !cr.extensions_lower.is_empty() && cr.extensions_lower.iter().any(|e| e == ext_lower) {
            return Some(300 + ext_lower.len());
        }
    }

    None
}

pub fn safety_strictness(s: Safety) -> u8 {
    match s {
        Safety::Locked => 5,
        Safety::NotRecommended => 4,
        Safety::Review => 3,
        Safety::Rebuildable => 2,
        Safety::Safe => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::loader::load_default_rules;
    use crate::sandbox::{build_sandbox_fixture, default_sandbox_root};

    #[test]
    fn test_precedence_and_ancestor_override_in_sandbox() {
        let root = default_sandbox_root().join("phase3-precedence-unit");
        let _ = std::fs::remove_dir_all(&root);
        build_sandbox_fixture(&root).expect("fixture");

        let resolver = PathResolver::for_sandbox(&root);
        let rules = load_default_rules().expect("rules");
        let clf = Classifier::new(resolver, rules);

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let three_days_ago_ms = now_ms - 3 * 86_400_000;

        // Chrome User Data is NotRecommended, but Cache inside has overrides_ancestor=true -> Safe
        let chrome_profile = root.join(r"FakeProfile\AppData\Local\Google\Chrome\User Data");
        let r_prof = clf.classify_path(&chrome_profile, true, now_ms, false, false);
        assert_eq!(r_prof.safety, Safety::NotRecommended);

        let chrome_cache = root.join(r"FakeProfile\AppData\Local\Google\Chrome\User Data\Default\Cache");
        let r_cache = clf.classify_path(&chrome_cache, true, now_ms, false, true);
        assert_eq!(r_cache.safety, Safety::Safe);

        // min_age_days=1 on Temp: old_junk is Safe, fresh.tmp is Review
        let old_tmp = root.join(r"FakeProfile\AppData\Local\Temp\old_junk.tmp");
        assert_eq!(
            clf.classify_path(&old_tmp, false, three_days_ago_ms, false, false)
                .safety,
            Safety::Safe
        );
        let fresh_tmp = root.join(r"FakeProfile\AppData\Local\Temp\fresh.tmp");
        assert_eq!(
            clf.classify_path(&fresh_tmp, false, now_ms, false, false)
                .safety,
            Safety::Review
        );

        // gitignored dist -> Rebuildable; non-ignored dist -> Review
        let web_dist = root.join(r"FakeProfile\Projects\web-app\dist");
        assert_eq!(
            clf.classify_path(&web_dist, true, now_ms, false, false).safety,
            Safety::Rebuildable
        );
        let non_ig_dist = root.join(r"FakeProfile\Projects\dist-not-ignored\dist");
        assert_eq!(
            clf.classify_path(&non_ig_dist, true, now_ms, false, false).safety,
            Safety::Review
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
