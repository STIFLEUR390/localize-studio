use std::collections::BTreeSet;

use localize_domain::{ExtractionReport, Issue, ProjectConfig, Severity};

/// Validation syntaxique des clés et des valeurs.
pub(crate) fn validate(report: &ExtractionReport, config: &ProjectConfig, issues: &mut Vec<Issue>) {
    for usage in &report.usages {
        if invalid_key(&usage.key) {
            issues.push(
                Issue::new(
                    "invalid-key",
                    Severity::Error,
                    format!("clé i18n invalide : {}", usage.key),
                )
                .at(&usage.file, Some(usage.span.line))
                .with_key(&usage.key)
                .with_fix("utiliser une clé sans espace, sans segment vide et sans point en bord"),
            );
        }
    }

    for resource in &report.resources {
        if invalid_key(&resource.key) {
            issues.push(
                Issue::new(
                    "invalid-key",
                    Severity::Error,
                    format!("clé de ressource invalide : {}", resource.key),
                )
                .at(&resource.file, None)
                .with_key(&resource.key)
                .with_locale(resource.locale.clone()),
            );
        }
        if resource.value.trim().is_empty() {
            issues.push(
                Issue::new(
                    "empty-translation",
                    Severity::Warning,
                    format!("traduction vide pour {}", resource.key),
                )
                .at(&resource.file, None)
                .with_key(&resource.key)
                .with_locale(resource.locale.clone())
                .with_fix("renseigner une valeur ou retirer la clé"),
            );
        }
    }

    let locales: BTreeSet<_> = std::iter::once(&config.source_locale)
        .chain(config.target_locales.iter())
        .collect();
    for locale in locales {
        if !report
            .resources
            .iter()
            .any(|resource| &resource.locale == locale)
        {
            issues.push(
                Issue::new(
                    "missing-locale",
                    Severity::Error,
                    format!("aucune ressource pour la locale {locale}"),
                )
                .with_locale(locale.clone())
                .with_fix("ajouter un fichier de ressources pour cette locale"),
            );
        }
    }
}

pub(crate) fn invalid_key(key: &str) -> bool {
    key.is_empty()
        || key.trim() != key
        || key.starts_with('.')
        || key.ends_with('.')
        || key.contains("..")
        || key.chars().any(char::is_whitespace)
}
