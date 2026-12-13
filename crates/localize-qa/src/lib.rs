//! QA déterministe : aucune règle ne dépend d'un modèle ni d'un réseau.

mod coverage;
mod custom;
mod duplicates;
mod keys;
mod placeholders;

use localize_domain::{ExtractionReport, Issue, ProjectConfig, Severity};

pub use placeholders::placeholders;

pub fn validate(report: &ExtractionReport, config: &ProjectConfig) -> Vec<Issue> {
    validate_with_rules(report, config, &[])
}

pub fn validate_with_rules(
    report: &ExtractionReport,
    config: &ProjectConfig,
    rules: &[localize_domain::CustomQaRule],
) -> Vec<Issue> {
    let mut issues = Vec::new();
    for error in &report.errors {
        issues.push(Issue::new(
            "extraction-error",
            Severity::Warning,
            error.clone(),
        ));
    }
    keys::validate(report, config, &mut issues);
    placeholders::validate(report, config, &mut issues);
    coverage::validate(report, config, &mut issues);
    duplicates::validate(report, config, &mut issues);
    custom::validate(report, rules, &mut issues);
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{CoverageStats, ExtractionReport, Locale, ResourceKey};

    fn config() -> ProjectConfig {
        ProjectConfig::new(
            Locale::parse("en").unwrap(),
            vec![Locale::parse("fr").unwrap()],
        )
    }

    fn resource(key: &str, locale: &str, value: &str) -> ResourceKey {
        ResourceKey {
            key: key.into(),
            locale: Locale::parse(locale).unwrap(),
            value: value.into(),
            file: format!("locales/{locale}.json"),
        }
    }

    fn report(resources: Vec<ResourceKey>) -> ExtractionReport {
        ExtractionReport {
            generated_at: 0,
            candidates: Vec::new(),
            usages: Vec::new(),
            resources,
            coverage: CoverageStats::default(),
            errors: Vec::new(),
        }
    }

    #[test]
    fn flags_invalid_keys_and_empty_values() {
        let report = report(vec![
            resource("home.title", "en", "Home"),
            resource(".bad", "en", "Bad"),
            resource("menu", "en", "   "),
            resource("home.title", "fr", "Accueil"),
        ]);
        let issues = validate(&report, &config());
        assert!(issues.iter().any(|issue| issue.rule_id == "invalid-key"));
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "empty-translation"));
    }

    #[test]
    fn flags_a_missing_locale() {
        let report = report(vec![resource("home.title", "en", "Home")]);
        let issues = validate(&report, &config());
        let missing = issues
            .iter()
            .find(|issue| issue.rule_id == "missing-locale")
            .expect("missing locale issue");
        assert_eq!(missing.locale.as_ref().unwrap().as_str(), "fr");
        assert_eq!(missing.severity, Severity::Error);
    }

    #[test]
    fn valid_project_has_no_key_issue() {
        let report = report(vec![
            resource("home.title", "en", "Home"),
            resource("home.title", "fr", "Accueil"),
        ]);
        let issues = validate(&report, &config());
        assert!(!issues.iter().any(|issue| issue.rule_id == "invalid-key"));
        assert!(!issues.iter().any(|issue| issue.rule_id == "missing-locale"));
    }
}
