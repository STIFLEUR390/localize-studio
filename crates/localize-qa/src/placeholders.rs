use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use localize_domain::{ExtractionReport, Issue, Locale, ProjectConfig, Severity};
use regex::Regex;

static HANDLEBARS: OnceLock<Regex> = OnceLock::new();
static PRINTF: OnceLock<Regex> = OnceLock::new();

/// Placeholders manquants, supplémentaires, dupliqués ou désordonnés.
pub(crate) fn validate(report: &ExtractionReport, config: &ProjectConfig, issues: &mut Vec<Issue>) {
    let mut values: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for resource in &report.resources {
        values.insert(
            (resource.key.as_str(), resource.locale.as_str()),
            resource.value.as_str(),
        );
    }

    for resource in &report.resources {
        if !balanced(&resource.value) {
            issues.push(
                Issue::new(
                    "invalid-icu",
                    Severity::Error,
                    format!("accolades ICU non équilibrées dans {}", resource.key),
                )
                .with_key(&resource.key)
                .with_locale(resource.locale.clone())
                .at(&resource.file, None)
                .with_evidence(resource.value.clone())
                .with_fix("équilibrer les accolades ou échapper les accolades littérales"),
            );
        }
    }

    let source = config.source_locale.as_str();
    let source_keys: BTreeSet<&str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == config.source_locale)
        .map(|resource| resource.key.as_str())
        .collect();

    for key in source_keys {
        let Some(source_value) = values.get(&(key, source)) else {
            continue;
        };
        let source_placeholders = placeholders(source_value);
        if has_duplicates(&source_placeholders) {
            issue_duplicate(
                issues,
                report,
                key,
                config.source_locale.as_str(),
                source_value,
            );
        }

        for locale in &config.target_locales {
            let Some(value) = values.get(&(key, locale.as_str())) else {
                continue;
            };
            let target_placeholders = placeholders(value);
            let source_set: BTreeSet<&String> = source_placeholders.iter().collect();
            let target_set: BTreeSet<&String> = target_placeholders.iter().collect();

            for missing in source_set.difference(&target_set) {
                issues.push(
                    Issue::new(
                        "placeholder-missing",
                        Severity::Error,
                        format!("placeholder {missing} absent de {key} ({locale})"),
                    )
                    .with_key(key)
                    .with_locale(locale.clone())
                    .at(resource_file(report, key, locale.as_str()), None)
                    .with_evidence((*value).to_string())
                    .with_fix(format!("ajouter {missing} dans la traduction")),
                );
            }
            for extra in target_set.difference(&source_set) {
                issues.push(
                    Issue::new(
                        "placeholder-extra",
                        Severity::Error,
                        format!("placeholder {extra} inconnu dans {key} ({locale})"),
                    )
                    .with_key(key)
                    .with_locale(locale.clone())
                    .at(resource_file(report, key, locale.as_str()), None)
                    .with_evidence((*value).to_string()),
                );
            }
            if source_set == target_set && source_placeholders != target_placeholders {
                issues.push(
                    Issue::new(
                        "placeholder-order",
                        Severity::Warning,
                        format!("ordre des placeholders différent pour {key} ({locale})"),
                    )
                    .with_key(key)
                    .with_locale(locale.clone())
                    .at(resource_file(report, key, locale.as_str()), None)
                    .with_evidence((*value).to_string()),
                );
            }
            if has_duplicates(&target_placeholders) {
                issue_duplicate(issues, report, key, locale.as_str(), value);
            }
        }
    }
}

fn issue_duplicate(
    issues: &mut Vec<Issue>,
    report: &ExtractionReport,
    key: &str,
    locale: &str,
    value: &str,
) {
    let mut issue = Issue::new(
        "placeholder-duplicate",
        Severity::Warning,
        format!("placeholder dupliqué dans {key} ({locale})"),
    )
    .with_key(key)
    .at(resource_file(report, key, locale), None)
    .with_evidence(value);
    if let Ok(parsed) = locale.parse::<Locale>() {
        issue = issue.with_locale(parsed);
    }
    issues.push(issue);
}

fn resource_file(report: &ExtractionReport, key: &str, locale: &str) -> String {
    report
        .resources
        .iter()
        .find(|resource| resource.key == key && resource.locale.as_str() == locale)
        .map(|resource| resource.file.clone())
        .unwrap_or_else(|| format!("locales/{locale}.json"))
}

/// Vérifie l'équilibre des accolades ICU, en ignorant les échappements `'`.
fn balanced(value: &str) -> bool {
    let mut depth = 0i32;
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' => escaped = true,
            '\'' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn has_duplicates(placeholders: &[String]) -> bool {
    let unique: BTreeSet<&String> = placeholders.iter().collect();
    unique.len() != placeholders.len()
}

/// Extrait les placeholders ICU, handlebars, printf et `${...}` dans l'ordre.
pub fn placeholders(value: &str) -> Vec<String> {
    let mut found = Vec::new();
    let handlebars = HANDLEBARS
        .get_or_init(|| Regex::new(r"\{\{\s*([^{}]+?)\s*\}\}").expect("regex handlebars valide"));
    let mut work = String::with_capacity(value.len());
    let mut last = 0;
    for captures in handlebars.captures_iter(value) {
        let all = captures.get(0).expect("match complet");
        work.push_str(&value[last..all.start()]);
        work.extend(std::iter::repeat_n(' ', all.end() - all.start()));
        if let Some(name) = captures.get(1) {
            found.push(name.as_str().trim().to_string());
        }
        last = all.end();
    }
    work.push_str(&value[last..]);

    for name in icu_names(&work) {
        found.push(name);
    }

    let printf = PRINTF.get_or_init(|| {
        Regex::new(r"%(?:\d+\$)?[-+ 0#]*\d*(?:\.\d+)?[a-zA-Z]").expect("regex printf")
    });
    for matched in printf.find_iter(value) {
        if matched.as_str() != "%%" {
            found.push(matched.as_str().to_string());
        }
    }
    found
}

fn icu_names(value: &str) -> Vec<String> {
    let bytes = value.as_bytes();
    let mut names = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'{' {
            index += 1;
            continue;
        }
        let start = index;
        let mut depth = 0usize;
        let mut end = None;
        for (offset, byte) in bytes[index..].iter().enumerate() {
            match byte {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(index + offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            break;
        };
        let content = &value[start + 1..end];
        let name = content
            .split(',')
            .next()
            .unwrap_or_default()
            .trim()
            .trim_start_matches('$')
            .trim();
        if !name.is_empty() && !name.contains('{') {
            names.push(name.to_string());
        }
        index = end + 1;
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{CoverageStats, Locale, ResourceKey};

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

    fn issues_for(source: &str, target: &str) -> Vec<Issue> {
        let report = ExtractionReport {
            generated_at: 0,
            candidates: Vec::new(),
            usages: Vec::new(),
            resources: vec![
                resource("greeting", "en", source),
                resource("greeting", "fr", target),
            ],
            coverage: CoverageStats::default(),
            errors: Vec::new(),
        };
        let mut issues = Vec::new();
        validate(&report, &config(), &mut issues);
        issues
    }

    #[test]
    fn extracts_icu_handlebars_and_printf() {
        assert_eq!(placeholders("Hello {name}"), vec!["name"]);
        assert_eq!(
            placeholders("{count, plural, one{# item} other{# items}}"),
            vec!["count"]
        );
        assert_eq!(placeholders("Bonjour {{ user }}"), vec!["user"]);
        assert_eq!(placeholders("Value: %s and %1$d"), vec!["%s", "%1$d"]);
    }

    #[test]
    fn flags_missing_and_extra_placeholders() {
        let issues = issues_for("Hello {name}", "Bonjour");
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "placeholder-missing"));

        let issues = issues_for("Hello", "Bonjour {name}");
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "placeholder-extra"));
    }

    #[test]
    fn flags_duplicates_and_order() {
        let issues = issues_for("Hello {first} {last}", "Bonjour {first} {first}");
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "placeholder-duplicate"));

        let issues = issues_for("{first} {last}", "{last} {first}");
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "placeholder-order"));
    }

    #[test]
    fn flags_unbalanced_icu_braces() {
        let report = ExtractionReport {
            generated_at: 0,
            candidates: Vec::new(),
            usages: Vec::new(),
            resources: vec![resource("greeting", "en", "{count, plural, one{# item}")],
            coverage: CoverageStats::default(),
            errors: Vec::new(),
        };
        let mut issues = Vec::new();
        validate(&report, &config(), &mut issues);
        assert!(issues.iter().any(|issue| issue.rule_id == "invalid-icu"));
    }

    #[test]
    fn accepts_matching_placeholders_in_any_language() {
        let issues = issues_for(
            "{count, plural, one{# item} other{# items}}",
            "{count, plural, one{# article} other{# articles}}",
        );
        assert!(issues.is_empty());
    }
}
