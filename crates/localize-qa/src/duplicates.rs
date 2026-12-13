use std::collections::{BTreeMap, BTreeSet};

use localize_domain::{CandidateKind, ExtractionReport, Issue, ProjectConfig, Severity};

const MIN_SIMILARITY: f64 = 0.8;

/// Doublons exacts et candidats proches, sans embeddings.
pub(crate) fn validate(
    report: &ExtractionReport,
    _config: &ProjectConfig,
    issues: &mut Vec<Issue>,
) {
    duplicate_keys(report, issues);
    duplicate_values(report, issues);
    duplicate_hardcoded(report, issues);
    similar_hardcoded(report, issues);
}

/// Même clé définie dans deux fichiers pour une locale : ambiguïté de résolution.
fn duplicate_keys(report: &ExtractionReport, issues: &mut Vec<Issue>) {
    let mut seen: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for resource in &report.resources {
        seen.entry((resource.key.as_str(), resource.locale.as_str()))
            .or_default()
            .push(resource.file.as_str());
    }
    for ((key, locale), files) in seen {
        let unique: BTreeSet<&str> = files.iter().copied().collect();
        if unique.len() > 1 {
            issues.push(
                Issue::new(
                    "duplicate-key",
                    Severity::Warning,
                    format!("clé {key} définie dans plusieurs fichiers pour {locale}"),
                )
                .with_key(key)
                .at(files[0], None)
                .with_evidence(unique.into_iter().collect::<Vec<_>>().join(", "))
                .with_fix("garder une seule définition par locale"),
            );
        }
    }
}

/// Même valeur exacte sous plusieurs clés, dans une même locale.
fn duplicate_values(report: &ExtractionReport, issues: &mut Vec<Issue>) {
    let mut groups: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for resource in &report.resources {
        let value = resource.value.trim();
        if value.is_empty() {
            continue;
        }
        groups
            .entry((resource.locale.as_str(), value))
            .or_default()
            .push(resource.key.as_str());
    }
    for ((locale, value), keys) in groups {
        let unique: BTreeSet<&str> = keys.iter().copied().collect();
        if unique.len() > 1 {
            let mut list: Vec<&str> = unique.into_iter().collect();
            list.sort_unstable();
            let key = list[0];
            issues.push(
                Issue::new(
                    "duplicate-translation",
                    Severity::Info,
                    format!(
                        "même valeur pour {} clés en {locale} : {}",
                        list.len(),
                        list.join(", ")
                    ),
                )
                .with_key(key)
                .with_locale(locale.parse().expect("locale de ressource déjà validée"))
                .with_evidence(value)
                .with_fix("fusionner les clés si la traduction est réellement identique"),
            );
        }
    }
}

/// Texte en dur répété à plusieurs endroits.
fn duplicate_hardcoded(report: &ExtractionReport, issues: &mut Vec<Issue>) {
    let mut groups: BTreeMap<String, Vec<&localize_domain::StringCandidate>> = BTreeMap::new();
    for candidate in &report.candidates {
        if candidate.kind != CandidateKind::HardcodedText {
            continue;
        }
        groups
            .entry(normalize(&candidate.text))
            .or_default()
            .push(candidate);
    }
    for (_, candidates) in groups {
        if candidates.len() < 2 {
            continue;
        }
        let first = candidates[0];
        issues.push(
            Issue::new(
                "duplicate-hardcoded-text",
                Severity::Warning,
                format!(
                    "texte en dur répété {} fois : {}",
                    candidates.len(),
                    first.text
                ),
            )
            .at(&first.file, Some(first.span.line))
            .with_evidence(first.text.clone())
            .with_fix("extraire ce texte dans une clé i18n"),
        );
    }
}

/// Textes en dur proches (Jaccard sur les mots), pour éviter deux clés pour la
/// même phrase.
fn similar_hardcoded(report: &ExtractionReport, issues: &mut Vec<Issue>) {
    let mut unique: BTreeMap<String, &localize_domain::StringCandidate> = BTreeMap::new();
    for candidate in &report.candidates {
        if candidate.kind != CandidateKind::HardcodedText {
            continue;
        }
        let normalized = normalize(&candidate.text);
        if tokens(&normalized).len() < 2 {
            continue;
        }
        unique.entry(normalized).or_insert(candidate);
    }
    let entries: Vec<(String, &localize_domain::StringCandidate)> = unique
        .into_iter()
        .map(|(key, value)| (key, value))
        .collect();
    let mut reported = 0usize;
    for (index, (normalized, candidate)) in entries.iter().enumerate() {
        for (other_normalized, other) in entries.iter().skip(index + 1) {
            if reported >= 25 {
                return;
            }
            let score = jaccard(normalized, other_normalized);
            if score >= MIN_SIMILARITY {
                issues.push(
                    Issue::new(
                        "similar-hardcoded-text",
                        Severity::Info,
                        format!(
                            "textes proches ({} %) : {} / {}",
                            (score * 100.0).round() as u32,
                            candidate.text,
                            other.text
                        ),
                    )
                    .at(&candidate.file, Some(candidate.span.line))
                    .with_evidence(format!("{} — {}", candidate.text, other.text))
                    .with_fix("choisir une formulation commune avant d'extraire la clé"),
                );
                reported += 1;
            }
        }
    }
}

fn normalize(value: &str) -> String {
    tokens(value).join(" ")
}

fn tokens(value: &str) -> Vec<String> {
    value
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(|token| token.to_lowercase())
        .collect()
}

fn jaccard(left: &str, right: &str) -> f64 {
    let left: BTreeSet<String> = tokens(left).into_iter().collect();
    let right: BTreeSet<String> = tokens(right).into_iter().collect();
    let union = left.union(&right).count();
    if union == 0 {
        return 0.0;
    }
    left.intersection(&right).count() as f64 / union as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{CandidateKind, CoverageStats, Locale, ResourceKey, SourceSpan};

    fn config() -> ProjectConfig {
        ProjectConfig::new(
            Locale::parse("en").unwrap(),
            vec![Locale::parse("fr").unwrap()],
        )
    }

    fn resource(key: &str, locale: &str, value: &str, file: &str) -> ResourceKey {
        ResourceKey {
            key: key.into(),
            locale: Locale::parse(locale).unwrap(),
            value: value.into(),
            file: file.into(),
        }
    }

    fn candidate(text: &str, line: u32) -> localize_domain::StringCandidate {
        localize_domain::StringCandidate {
            file: "src/app.ts".into(),
            text: text.into(),
            kind: CandidateKind::HardcodedText,
            confidence: 40,
            span: SourceSpan {
                line,
                column: 1,
                start: 0,
                end: 1,
            },
        }
    }

    fn report(
        resources: Vec<ResourceKey>,
        candidates: Vec<localize_domain::StringCandidate>,
    ) -> ExtractionReport {
        ExtractionReport {
            generated_at: 0,
            candidates,
            usages: Vec::new(),
            resources,
            coverage: CoverageStats::default(),
            errors: Vec::new(),
        }
    }

    fn run(report: &ExtractionReport) -> Vec<Issue> {
        let mut issues = Vec::new();
        validate(report, &config(), &mut issues);
        issues
    }

    #[test]
    fn flags_duplicate_resource_keys_and_values() {
        let report = report(
            vec![
                resource("home.title", "en", "Home", "locales/en.json"),
                resource("home.title", "en", "Home", "locales/extra.json"),
                resource("home.heading", "en", "Home", "locales/en.json"),
            ],
            Vec::new(),
        );
        let issues = run(&report);
        assert!(issues.iter().any(|issue| issue.rule_id == "duplicate-key"));
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "duplicate-translation"));
    }

    #[test]
    fn flags_repeated_and_similar_hardcoded_text() {
        let report = report(
            Vec::new(),
            vec![
                candidate("Please save your changes now", 1),
                candidate("Please save your changes", 5),
                candidate("Totally different sentence", 9),
            ],
        );
        let issues = run(&report);
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "similar-hardcoded-text"));
    }

    #[test]
    fn flags_exact_repetition() {
        let report = report(
            Vec::new(),
            vec![candidate("Welcome", 1), candidate("welcome", 4)],
        );
        let issues = run(&report);
        assert!(issues
            .iter()
            .any(|issue| issue.rule_id == "duplicate-hardcoded-text"));
    }

    #[test]
    fn accepts_unique_content() {
        let report = report(
            vec![resource("home.title", "en", "Home", "locales/en.json")],
            vec![candidate("Completely unique sentence", 1)],
        );
        assert!(run(&report).is_empty());
    }
}
