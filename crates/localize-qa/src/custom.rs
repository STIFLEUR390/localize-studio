use regex::Regex;

use localize_domain::{CustomQaRule, ExtractionReport, Issue, RuleCheck, Severity};

pub(crate) fn validate(report: &ExtractionReport, rules: &[CustomQaRule], issues: &mut Vec<Issue>) {
    for rule in rules {
        let key_pattern = match &rule.key_pattern {
            Some(pattern) => match Regex::new(pattern) {
                Ok(regex) => Some(regex),
                Err(error) => {
                    issues.push(
                        Issue::new(
                            "invalid-custom-rule",
                            Severity::Warning,
                            format!("règle {} : regex de clé invalide ({error})", rule.id),
                        )
                        .with_key(&rule.id),
                    );
                    continue;
                }
            },
            None => None,
        };
        let check = compile_check(rule, issues);
        let Some(check) = check else {
            continue;
        };
        for resource in &report.resources {
            if rule
                .locale
                .as_ref()
                .is_some_and(|locale| locale != &resource.locale)
            {
                continue;
            }
            if key_pattern
                .as_ref()
                .is_some_and(|regex| !regex.is_match(&resource.key))
            {
                continue;
            }
            if violates(&check, &resource.value) {
                issues.push(
                    Issue::new(
                        format!("custom:{}", rule.id),
                        rule.severity,
                        rule.message.clone(),
                    )
                    .with_key(&resource.key)
                    .with_locale(resource.locale.clone())
                    .at(&resource.file, None)
                    .with_evidence(resource.value.clone()),
                );
            }
        }
    }
}

enum CompiledCheck {
    Regex {
        regex: Regex,
        must_match: bool,
    },
    Length {
        min: Option<usize>,
        max: Option<usize>,
    },
    Contains(String),
}

fn compile_check(rule: &CustomQaRule, issues: &mut Vec<Issue>) -> Option<CompiledCheck> {
    match &rule.check {
        RuleCheck::Regex {
            pattern,
            must_match,
        } => match Regex::new(pattern) {
            Ok(regex) => Some(CompiledCheck::Regex {
                regex,
                must_match: *must_match,
            }),
            Err(error) => {
                issues.push(
                    Issue::new(
                        "invalid-custom-rule",
                        Severity::Warning,
                        format!("règle {} : regex invalide ({error})", rule.id),
                    )
                    .with_key(&rule.id),
                );
                None
            }
        },
        RuleCheck::Length { min, max } => Some(CompiledCheck::Length {
            min: *min,
            max: *max,
        }),
        RuleCheck::Contains { text } => Some(CompiledCheck::Contains(text.to_lowercase())),
    }
}

fn violates(check: &CompiledCheck, value: &str) -> bool {
    match check {
        CompiledCheck::Regex { regex, must_match } => regex.is_match(value) != *must_match,
        CompiledCheck::Length { min, max } => {
            let length = value.chars().count();
            min.is_some_and(|min| length < min) || max.is_some_and(|max| length > max)
        }
        CompiledCheck::Contains(text) => !value.to_lowercase().contains(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{CoverageStats, Locale, ResourceKey};

    fn resource(key: &str, locale: &str, value: &str) -> ResourceKey {
        ResourceKey {
            key: key.into(),
            locale: Locale::parse(locale).unwrap(),
            value: value.into(),
            file: format!("locales/{locale}.json"),
        }
    }

    fn report(values: &[(&str, &str, &str)]) -> ExtractionReport {
        ExtractionReport {
            generated_at: 0,
            candidates: Vec::new(),
            usages: Vec::new(),
            resources: values
                .iter()
                .map(|(key, locale, value)| resource(key, locale, value))
                .collect(),
            coverage: CoverageStats::default(),
            errors: Vec::new(),
        }
    }

    fn rule(check: RuleCheck, locale: Option<&str>) -> CustomQaRule {
        CustomQaRule {
            id: "no-todo".into(),
            message: "TODO interdit".into(),
            severity: Severity::Error,
            locale: locale.map(|locale| Locale::parse(locale).unwrap()),
            key_pattern: None,
            check,
        }
    }

    #[test]
    fn flags_forbidden_pattern_and_length() {
        let mut issues = Vec::new();
        validate(
            &report(&[("home.title", "fr", "TODO traduire")]),
            &[rule(
                RuleCheck::Regex {
                    pattern: "TODO".into(),
                    must_match: false,
                },
                None,
            )],
            &mut issues,
        );
        assert!(issues.iter().any(|issue| issue.rule_id == "custom:no-todo"));

        let mut issues = Vec::new();
        validate(
            &report(&[("home.title", "fr", "Court")]),
            &[rule(
                RuleCheck::Length {
                    min: Some(10),
                    max: None,
                },
                None,
            )],
            &mut issues,
        );
        assert!(issues.iter().any(|issue| issue.rule_id == "custom:no-todo"));
    }

    #[test]
    fn respects_locale_and_terminology() {
        let mut issues = Vec::new();
        validate(
            &report(&[
                ("home.title", "fr", "espace de travail"),
                ("home.title", "de", "Arbeitsbereich"),
            ]),
            &[rule(
                RuleCheck::Contains {
                    text: "espace de travail".into(),
                },
                Some("fr"),
            )],
            &mut issues,
        );
        assert!(issues.is_empty());

        validate(
            &report(&[("home.title", "fr", "atelier")]),
            &[rule(
                RuleCheck::Contains {
                    text: "espace de travail".into(),
                },
                Some("fr"),
            )],
            &mut issues,
        );
        assert_eq!(issues.len(), 1);
    }
}
