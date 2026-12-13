use std::fs;
use std::path::Path;

use localize_domain::{Locale, MemoryHit, TranslationMemoryEntry};

use crate::error::ContextError;

pub const MEMORY_PATH: &str = ".localize/memory.json";

pub fn load_memory(root: &Path) -> Result<Vec<TranslationMemoryEntry>, ContextError> {
    let path = root.join(MEMORY_PATH);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(&path).map_err(|source| ContextError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| ContextError::Json { path, source })
}

pub fn save_memory(root: &Path, entries: &[TranslationMemoryEntry]) -> Result<(), ContextError> {
    let path = root.join(MEMORY_PATH);
    let mut bytes = serde_json::to_vec_pretty(entries).expect("mémoire sérialisable");
    bytes.push(b'\n');
    localize_resources::write_atomic_bytes(&path, &bytes, None).map_err(|error| ContextError::Io {
        path: path.clone(),
        source: std::io::Error::other(error.to_string()),
    })
}

/// Ajoute ou remplace une traduction approuvée (même source normalisée + locale).
pub fn add_entry(
    entries: &mut Vec<TranslationMemoryEntry>,
    entry: TranslationMemoryEntry,
) -> Result<(), ContextError> {
    if entry.source_text.trim().is_empty() || entry.target_text.trim().is_empty() {
        return Err(ContextError::Invalid(
            "une entrée de mémoire exige un texte source et cible".into(),
        ));
    }
    let normalized = normalize(&entry.source_text);
    entries.retain(|existing| {
        !(existing.target_locale == entry.target_locale
            && existing.source_locale == entry.source_locale
            && normalize(&existing.source_text) == normalized)
    });
    entries.push(entry);
    entries.sort_by(|left, right| right.approved_at.cmp(&left.approved_at));
    Ok(())
}

pub fn search(
    entries: &[TranslationMemoryEntry],
    source_text: &str,
    target_locale: &Locale,
) -> Option<MemoryHit> {
    let normalized = normalize(source_text);
    let mut best: Option<(u8, &TranslationMemoryEntry)> = None;
    for entry in entries
        .iter()
        .filter(|entry| &entry.target_locale == target_locale)
    {
        let candidate = normalize(&entry.source_text);
        let score = if candidate == normalized {
            100
        } else {
            (jaccard(&normalized, &candidate) * 100.0).round() as u8
        };
        if score >= 75 && best.is_none_or(|(current, _)| score > current) {
            best = Some((score, entry));
        }
    }
    best.map(|(score, entry)| MemoryHit {
        entry: entry.clone(),
        score,
        reason: if score == 100 {
            "correspondance exacte".into()
        } else {
            format!("similarité {score} %")
        },
    })
}

fn normalize(value: &str) -> String {
    value
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(|token| token.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ")
}

fn jaccard(left: &str, right: &str) -> f64 {
    use std::collections::BTreeSet;
    let left: BTreeSet<&str> = left.split_whitespace().collect();
    let right: BTreeSet<&str> = right.split_whitespace().collect();
    let union = left.union(&right).count();
    if union == 0 {
        return 0.0;
    }
    left.intersection(&right).count() as f64 / union as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(source: &str, target: &str, locale: &str) -> TranslationMemoryEntry {
        TranslationMemoryEntry {
            source_locale: Locale::parse("en").unwrap(),
            target_locale: Locale::parse(locale).unwrap(),
            source_text: source.into(),
            target_text: target.into(),
            key: None,
            provider: Some("test".into()),
            approved_at: 1,
        }
    }

    #[test]
    fn finds_exact_and_similar_entries() {
        let entries = vec![
            entry("Please save your changes", "Veuillez enregistrer", "fr"),
            entry("Delete this item", "Supprimer cet élément", "fr"),
        ];
        let exact = search(
            &entries,
            "Please save your changes",
            &Locale::parse("fr").unwrap(),
        )
        .unwrap();
        assert_eq!(exact.score, 100);
        assert_eq!(exact.entry.target_text, "Veuillez enregistrer");

        let similar = search(
            &entries,
            "Please save changes",
            &Locale::parse("fr").unwrap(),
        )
        .unwrap();
        assert!(similar.score >= 75);
        assert!(similar.reason.contains("similarité"));
    }

    #[test]
    fn keeps_locales_isolated_and_replaces_duplicates() {
        let mut entries = vec![entry("Home", "Accueil", "fr")];
        assert!(search(&entries, "Home", &Locale::parse("de").unwrap()).is_none());
        add_entry(&mut entries, entry("Home", "Accueil 2", "fr")).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].target_text, "Accueil 2");
    }

    #[test]
    fn round_trips_through_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let entries = vec![entry("Home", "Accueil", "fr")];
        save_memory(dir.path(), &entries).unwrap();
        assert_eq!(load_memory(dir.path()).unwrap(), entries);
    }
}
