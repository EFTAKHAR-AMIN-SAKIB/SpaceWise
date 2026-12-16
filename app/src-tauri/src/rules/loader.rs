use std::collections::HashSet;

use globset::Glob;

use crate::error::AppError;
use crate::rules::model::{Rule, RuleSafety, RulesFile};

const EMBEDDED_RULES_JSON: &str = include_str!("../../resources/rules/cleanup-rules.json");

pub fn load_default_rules() -> Result<Vec<Rule>, AppError> {
    parse_and_validate_rules(EMBEDDED_RULES_JSON)
}

pub fn parse_and_validate_rules(json_str: &str) -> Result<Vec<Rule>, AppError> {
    let cleaned = json_str.trim_start_matches('\u{feff}');
    let parsed: RulesFile = serde_json::from_str(cleaned)
        .map_err(|e| AppError::InvalidInput(format!("Invalid rules JSON: {e}")))?;

    if parsed.schema_version != 1 {
        return Err(AppError::InvalidInput(format!(
            "Unsupported rules schema_version: {}",
            parsed.schema_version
        )));
    }

    let mut seen_ids = HashSet::new();
    for rule in &parsed.rules {
        if rule.id.trim().is_empty() {
            return Err(AppError::InvalidInput("Rule with empty id".to_string()));
        }
        if !seen_ids.insert(rule.id.clone()) {
            return Err(AppError::InvalidInput(format!(
                "Duplicate rule id: {}",
                rule.id
            )));
        }
        if rule.safety == RuleSafety::Locked {
            return Err(AppError::InvalidInput(format!(
                "Rule '{}' cannot set safety=locked (only guard.rs may lock)",
                rule.id
            )));
        }
        if rule.title.trim().is_empty()
            || rule.why.trim().is_empty()
            || rule.impact.trim().is_empty()
            || rule.undo.trim().is_empty()
        {
            return Err(AppError::InvalidInput(format!(
                "Rule '{}' is missing title/why/impact/undo explanation",
                rule.id
            )));
        }

        for g in rule
            .match_spec
            .paths
            .iter()
            .chain(&rule.match_spec.file_globs)
            .chain(&rule.match_spec.requires_marker)
        {
            let normalized = g.replace('\\', "/");
            Glob::new(&normalized).map_err(|e| {
                AppError::InvalidInput(format!("Invalid glob '{g}' in rule '{}': {e}", rule.id))
            })?;
        }
    }

    Ok(parsed.rules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_seed_rules_load_and_validate() {
        let rules = load_default_rules().expect("embedded cleanup-rules.json should validate");
        assert!(rules.len() >= 60);
    }

    #[test]
    fn test_rejects_locked_in_rules_json() {
        let bad = r#"{
          "schema_version": 1,
          "rules": [{
            "id": "bad.locked",
            "title": "Bad",
            "category": "system_junk",
            "safety": "locked",
            "match": { "paths": ["%TEMP%"] },
            "why": "x", "impact": "y", "undo": "z"
          }]
        }"#;
        assert!(parse_and_validate_rules(bad).is_err());
    }
}
