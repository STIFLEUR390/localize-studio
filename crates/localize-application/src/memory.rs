use std::path::Path;

use localize_domain::{Locale, MemoryHit, TranslationMemoryEntry};

use crate::error::AppError;
use crate::project::open_project;

pub fn memory(root: &Path) -> Result<Vec<TranslationMemoryEntry>, AppError> {
    let context = open_project(root)?;
    Ok(localize_context::load_memory(&context.root)?)
}

pub fn add_memory_entry(
    root: &Path,
    entry: TranslationMemoryEntry,
) -> Result<Vec<TranslationMemoryEntry>, AppError> {
    let context = open_project(root)?;
    let mut entries = localize_context::load_memory(&context.root)?;
    localize_context::add_entry(&mut entries, entry)?;
    localize_context::save_memory(&context.root, &entries)?;
    Ok(entries)
}

pub fn approve_memory(
    root: &Path,
    source_text: &str,
    target_text: &str,
    target_locale: Locale,
    key: Option<String>,
    provider: Option<String>,
) -> Result<Vec<TranslationMemoryEntry>, AppError> {
    let context = open_project(root)?;
    Ok(add_memory_entry(
        root,
        TranslationMemoryEntry {
            source_locale: context.config.source_locale.clone(),
            target_locale,
            source_text: source_text.to_string(),
            target_text: target_text.to_string(),
            key,
            provider,
            approved_at: crate::time::now_ms(),
        },
    )?)
}

pub fn search_memory(
    root: &Path,
    source_text: &str,
    target: Locale,
) -> Result<Option<MemoryHit>, AppError> {
    let context = open_project(root)?;
    let entries = localize_context::load_memory(&context.root)?;
    Ok(localize_context::search_memory(
        &entries,
        source_text,
        &target,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};

    fn entry(source: &str, target: &str) -> TranslationMemoryEntry {
        TranslationMemoryEntry {
            source_locale: Locale::parse("en").unwrap(),
            target_locale: Locale::parse("fr").unwrap(),
            source_text: source.into(),
            target_text: target.into(),
            key: None,
            provider: Some("test".into()),
            approved_at: 1,
        }
    }

    #[test]
    fn adds_and_searches_memory() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        add_memory_entry(dir.path(), entry("Home", "Accueil")).unwrap();
        let hit = search_memory(dir.path(), "Home", Locale::parse("fr").unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(hit.entry.target_text, "Accueil");
        assert_eq!(hit.score, 100);
        assert_eq!(memory(dir.path()).unwrap().len(), 1);
    }
}
