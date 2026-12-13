use std::collections::BTreeSet;

use localize_domain::{ExtractionReport, Issue, ProjectConfig, Severity, UsageStatus};

/// Clés utilisées sans ressource, traductions absentes et clés orphelines.
pub(crate) fn validate(report: &ExtractionReport, config: &ProjectConfig, issues: &mut Vec<Issue>) {
    let used: BTreeSet<&str> = report
        .usages
        .iter()
        .map(|usage| usage.key.as_str())
        .collect();

    for usage in &report.usages {
        if usage.status == UsageStatus::Missing {
            issues.push(
                Issue::new(
                    "missing-key",
                    Severity::Error,
                    format!(
                        "clé {} absente des ressources {}",
                        usage.key, config.source_locale
                    ),
                )
                .at(&usage.file, Some(usage.span.line))
                .with_key(&usage.key)
                .with_locale(config.source_locale.clone())
                .with_fix("ajouter la clé dans le fichier de la locale source"),
            );
        }
    }

    let mut seen_orphans = BTreeSet::new();
    let mut seen_untranslated = BTreeSet::new();
    for resource in &report.resources {
        if resource.locale != config.source_locale {
            continue;
        }
        if !used.contains(resource.key.as_str()) && seen_orphans.insert(resource.key.as_str()) {
            issues.push(
                Issue::new(
                    "orphan-key",
                    Severity::Warning,
                    format!("clé {} utilisée par aucune source", resource.key),
                )
                .at(&resource.file, None)
                .with_key(&resource.key)
                .with_locale(resource.locale.clone())
                .with_evidence(resource.value.clone())
                .with_fix("supprimer la clé ou l'utiliser dans le code"),
            );
        }
        for locale in &config.target_locales {
            let translated = report
                .resources
                .iter()
                .any(|other| other.key == resource.key && &other.locale == locale);
            if !translated && seen_untranslated.insert((resource.key.as_str(), locale.as_str())) {
                issues.push(
                    Issue::new(
                        "untranslated-key",
                        Severity::Warning,
                        format!("clé {} non traduite en {locale}", resource.key),
                    )
                    .at(&resource.file, None)
                    .with_key(&resource.key)
                    .with_locale(locale.clone())
                    .with_fix(format!("ajouter la clé {} dans {locale}", resource.key)),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{
        CoverageStats, KeyUsage, Locale, ResolvedUsage, ResourceKey, SourceSpan,
    };

    fn config() -> ProjectConfig {
        ProjectConfig::new(
            Locale::parse("en").unwrap(),
            vec![Locale::parse("fr").unwrap()],
        )
    }

    fn resource(key: &str, locale: &str) -> ResourceKey {
        ResourceKey {
            key: key.into(),
            locale: Locale::parse(locale).unwrap(),
            value: "value".into(),
            file: format!("locales/{locale}.json"),
        }
    }

    fn usage(key: &str, status: UsageStatus) -> ResolvedUsage {
        ResolvedUsage {
            key: key.into(),
            call: "t".into(),
            file: "src/app.ts".into(),
            span: SourceSpan {
                line: 1,
                column: 1,
                start: 0,
                end: 1,
            },
            status,
        }
    }

    fn report(resources: Vec<ResourceKey>, usages: Vec<ResolvedUsage>) -> ExtractionReport {
        ExtractionReport {
            generated_at: 0,
            candidates: Vec::new(),
            usages,
            resources,
            coverage: CoverageStats::default(),
            errors: Vec::new(),
        }
    }

    #[test]
    fn flags_missing_source_keys() {
        let report = report(
            vec![resource("home.title", "en"), resource("home.title", "fr")],
            vec![
                usage("home.title", UsageStatus::Resolved),
                usage("nope", UsageStatus::Missing),
            ],
        );
        let mut issues = Vec::new();
        validate(&report, &config(), &mut issues);
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "missing-key" && issue.key.as_deref() == Some("nope")));
    }

    #[test]
    fn flags_orphans_and_untranslated_keys() {
        let report = report(
            vec![resource("home.title", "en"), resource("unused", "en")],
            vec![usage("home.title", UsageStatus::Resolved)],
        );
        let mut issues = Vec::new();
        validate(&report, &config(), &mut issues);
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "orphan-key" && issue.key.as_deref() == Some("unused")));
        assert!(issues.iter().any(|issue| {
            issue.rule_id == "untranslated-key"
                && issue.key.as_deref() == Some("home.title")
                && issue.locale.as_ref().map(|locale| locale.as_str()) == Some("fr")
        }));
    }

    #[test]
    fn complete_project_has_no_coverage_issue() {
        let report = report(
            vec![resource("home.title", "en"), resource("home.title", "fr")],
            vec![usage("home.title", UsageStatus::Resolved)],
        );
        let mut issues = Vec::new();
        validate(&report, &config(), &mut issues);
        assert!(issues.is_empty(), "unexpected issues: {issues:?}");
    }
}
