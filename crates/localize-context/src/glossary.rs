use std::fs;
use std::path::Path;

use localize_domain::{GlossaryTerm, Locale};

use crate::error::ContextError;

pub const GLOSSARY_PATH: &str = ".localize/glossary.json";

pub fn load_glossary(root: &Path) -> Result<Vec<GlossaryTerm>, ContextError> {
    let path = root.join(GLOSSARY_PATH);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(&path).map_err(|source| ContextError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| ContextError::Json { path, source })
}

pub fn save_glossary(root: &Path, terms: &[GlossaryTerm]) -> Result<(), ContextError> {
    let path = root.join(GLOSSARY_PATH);
    let mut bytes = serde_json::to_vec_pretty(terms).expect("glossaire sérialisable");
    bytes.push(b'\n');
    localize_resources::write_atomic_bytes(&path, &bytes, None).map_err(|error| ContextError::Io {
        path: path.clone(),
        source: std::io::Error::other(error.to_string()),
    })
}

/// Ajoute ou remplace le terme pour la même locale.
pub fn upsert_term(
    terms: &mut Vec<GlossaryTerm>,
    mut term: GlossaryTerm,
) -> Result<(), ContextError> {
    term.source_term = term.source_term.trim().to_string();
    term.preferred = term.preferred.trim().to_string();
    if term.source_term.is_empty() || term.preferred.is_empty() {
        return Err(ContextError::Invalid(
            "le terme source et la traduction préférée sont requis".into(),
        ));
    }
    term.forbidden = term
        .forbidden
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect();
    term.forbidden.sort();
    term.forbidden.dedup();

    if let Some(existing) = terms.iter_mut().find(|existing| {
        existing.source_term.eq_ignore_ascii_case(&term.source_term)
            && existing.locale == term.locale
    }) {
        *existing = term;
    } else {
        terms.push(term);
    }
    terms.sort_by(|left, right| {
        left.source_term
            .to_lowercase()
            .cmp(&right.source_term.to_lowercase())
            .then_with(|| left.locale.cmp(&right.locale))
    });
    Ok(())
}

pub fn remove_term(terms: &mut Vec<GlossaryTerm>, source_term: &str, locale: &Locale) -> bool {
    let before = terms.len();
    terms.retain(|term| {
        !(term.source_term.eq_ignore_ascii_case(source_term) && &term.locale == locale)
    });
    terms.len() != before
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(source: &str, locale: &str, preferred: &str) -> GlossaryTerm {
        GlossaryTerm {
            source_term: source.into(),
            locale: Locale::parse(locale).unwrap(),
            preferred: preferred.into(),
            forbidden: vec!["mauvais".into(), " mauvais ".into()],
            definition: "Définition".into(),
            notes: String::new(),
        }
    }

    #[test]
    fn upserts_and_deduplicates() {
        let mut terms = Vec::new();
        upsert_term(&mut terms, term("workspace", "fr", "espace de travail")).unwrap();
        upsert_term(&mut terms, term("workspace", "fr", "espace")).unwrap();
        assert_eq!(terms.len(), 1);
        assert_eq!(terms[0].preferred, "espace");
        assert_eq!(terms[0].forbidden, vec!["mauvais".to_string()]);
    }

    #[test]
    fn keeps_locales_separate_and_removes_one() {
        let mut terms = Vec::new();
        upsert_term(&mut terms, term("workspace", "fr", "espace")).unwrap();
        upsert_term(&mut terms, term("workspace", "de", "Arbeitsbereich")).unwrap();
        assert_eq!(terms.len(), 2);
        assert!(remove_term(
            &mut terms,
            "Workspace",
            &Locale::parse("fr").unwrap()
        ));
        assert_eq!(terms.len(), 1);
        assert_eq!(terms[0].locale.as_str(), "de");
    }

    #[test]
    fn rejects_empty_terms() {
        let mut terms = Vec::new();
        assert!(upsert_term(&mut terms, term("  ", "fr", "x")).is_err());
        assert!(upsert_term(&mut terms, term("x", "fr", " ")).is_err());
    }

    #[test]
    fn round_trips_through_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut terms = Vec::new();
        upsert_term(&mut terms, term("workspace", "fr", "espace")).unwrap();
        save_glossary(dir.path(), &terms).unwrap();
        assert_eq!(load_glossary(dir.path()).unwrap(), terms);
    }
}
