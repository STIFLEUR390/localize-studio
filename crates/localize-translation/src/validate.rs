use std::collections::BTreeSet;

use localize_domain::{GlossaryTerm, TranslationRequest};

/// Contrôles déterministes d'une suggestion, avant toute écriture.
pub fn validate_suggestion(
    request: &TranslationRequest,
    suggestion: &str,
    glossary: &[GlossaryTerm],
) -> Vec<String> {
    let mut issues = Vec::new();
    if suggestion.trim().is_empty() {
        issues.push("suggestion vide".to_string());
        return issues;
    }
    let source = localize_qa::placeholders(&request.source_text);
    let translated = localize_qa::placeholders(suggestion);
    let source_set: BTreeSet<&String> = source.iter().collect();
    let translated_set: BTreeSet<&String> = translated.iter().collect();
    for missing in source_set.difference(&translated_set) {
        issues.push(format!("placeholder manquant : {missing}"));
    }
    for extra in translated_set.difference(&source_set) {
        issues.push(format!("placeholder inconnu : {extra}"));
    }
    let lower = suggestion.to_lowercase();
    for term in glossary
        .iter()
        .filter(|term| term.locale == request.target_locale)
    {
        for forbidden in &term.forbidden {
            if !forbidden.trim().is_empty() && lower.contains(&forbidden.to_lowercase()) {
                issues.push(format!("forme interdite : {forbidden}"));
            }
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::Locale;

    fn request(source: &str) -> TranslationRequest {
        TranslationRequest {
            key: "greeting".into(),
            source_locale: Locale::parse("en").unwrap(),
            target_locale: Locale::parse("fr").unwrap(),
            source_text: source.into(),
            context: String::new(),
        }
    }

    fn term() -> GlossaryTerm {
        GlossaryTerm {
            source_term: "workspace".into(),
            locale: Locale::parse("fr").unwrap(),
            preferred: "espace de travail".into(),
            forbidden: vec!["atelier".into()],
            definition: String::new(),
            notes: String::new(),
        }
    }

    #[test]
    fn accepts_a_complete_translation() {
        assert!(validate_suggestion(&request("Hello {name}"), "Bonjour {name}", &[]).is_empty());
    }

    #[test]
    fn flags_missing_and_extra_placeholders() {
        let issues = validate_suggestion(&request("Hello {name}"), "Bonjour", &[]);
        assert!(issues.iter().any(|issue| issue.contains("manquant")));
        let issues = validate_suggestion(&request("Hello"), "Bonjour {name}", &[]);
        assert!(issues.iter().any(|issue| issue.contains("inconnu")));
    }

    #[test]
    fn flags_empty_and_forbidden_terms() {
        assert!(!validate_suggestion(&request("Hello"), "   ", &[]).is_empty());
        let issues = validate_suggestion(&request("Hello"), "Voir l'atelier", &[term()]);
        assert!(issues.iter().any(|issue| issue.contains("atelier")));
    }
}
