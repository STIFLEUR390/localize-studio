use std::fs;
use std::path::Path;

use localize_domain::CustomQaRule;
use regex::Regex;

use crate::error::AppError;
use crate::project::open_project;

pub const QA_RULES_PATH: &str = ".localize/qa-rules.json";

pub fn qa_rules(root: &Path) -> Result<Vec<CustomQaRule>, AppError> {
    let context = open_project(root)?;
    Ok(load(&context.root)?)
}

pub fn add_qa_rule(root: &Path, rule: CustomQaRule) -> Result<Vec<CustomQaRule>, AppError> {
    let context = open_project(root)?;
    let mut rules = load(&context.root)?;
    validate_rule(&rule)?;
    if let Some(existing) = rules.iter_mut().find(|existing| existing.id == rule.id) {
        *existing = rule;
    } else {
        rules.push(rule);
    }
    rules.sort_by(|left, right| left.id.cmp(&right.id));
    save(&context.root, &rules)?;
    Ok(rules)
}

pub fn remove_qa_rule(root: &Path, id: &str) -> Result<Vec<CustomQaRule>, AppError> {
    let context = open_project(root)?;
    let mut rules = load(&context.root)?;
    rules.retain(|rule| rule.id != id);
    save(&context.root, &rules)?;
    Ok(rules)
}

pub(crate) fn load(root: &Path) -> Result<Vec<CustomQaRule>, AppError> {
    let path = root.join(QA_RULES_PATH);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(&path).map_err(|source| AppError::Io {
        path: path.clone(),
        source,
    })?;
    let rules: Vec<CustomQaRule> =
        serde_json::from_slice(&bytes).map_err(|source| AppError::Json { path, source })?;
    for rule in &rules {
        validate_rule(rule)?;
    }
    Ok(rules)
}

fn save(root: &Path, rules: &[CustomQaRule]) -> Result<(), AppError> {
    let path = root.join(QA_RULES_PATH);
    let mut bytes = serde_json::to_vec_pretty(rules).expect("règles sérialisables");
    bytes.push(b'\n');
    localize_resources::write_atomic_bytes(&path, &bytes, None)?;
    Ok(())
}

fn validate_rule(rule: &CustomQaRule) -> Result<(), AppError> {
    if rule.id.trim().is_empty() || rule.message.trim().is_empty() {
        return Err(AppError::Domain(
            localize_domain::DomainError::InvalidConfig(
                "une règle QA exige un identifiant et un message".into(),
            ),
        ));
    }
    if let Some(pattern) = &rule.key_pattern {
        Regex::new(pattern).map_err(|error| {
            AppError::Domain(localize_domain::DomainError::InvalidConfig(format!(
                "regex de clé invalide : {error}"
            )))
        })?;
    }
    if let localize_domain::RuleCheck::Regex { pattern, .. } = &rule.check {
        Regex::new(pattern).map_err(|error| {
            AppError::Domain(localize_domain::DomainError::InvalidConfig(format!(
                "regex de règle invalide : {error}"
            )))
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};
    use localize_domain::{RuleCheck, Severity};

    #[test]
    fn saves_upserts_and_removes_rules() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        let rule = CustomQaRule {
            id: "no-todo".into(),
            message: "TODO interdit".into(),
            severity: Severity::Error,
            locale: None,
            key_pattern: None,
            check: RuleCheck::Regex {
                pattern: "TODO".into(),
                must_match: false,
            },
        };
        add_qa_rule(dir.path(), rule).unwrap();
        assert_eq!(qa_rules(dir.path()).unwrap().len(), 1);
        remove_qa_rule(dir.path(), "no-todo").unwrap();
        assert!(qa_rules(dir.path()).unwrap().is_empty());
    }
}
