//! Extraction déterministe des chaînes et appels i18n dans les sources.
//!
//! Phase 2 : JavaScript, TypeScript et Vue, sans Tree-sitter. Le scanner ignore
//! les commentaires et reconnaît les littéraux chaîne, gabarits et appels i18n.

mod astro;
mod dart;
mod error;
mod go;
mod js;
mod markup;
mod php;
mod rust;
mod scanner;
mod svelte;
mod vue;

use std::fs;
use std::path::Path;

use localize_domain::{FileLanguage, KeyUsage, StringCandidate};

pub use error::ExtractError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractionOutput {
    pub candidates: Vec<StringCandidate>,
    pub usages: Vec<KeyUsage>,
}

pub fn extract_file(
    root: &Path,
    rel: &str,
    language: FileLanguage,
) -> Result<ExtractionOutput, ExtractError> {
    let path = root.join(rel);
    let bytes = fs::read(&path).map_err(|source| ExtractError::Io {
        path: path.clone(),
        source,
    })?;
    let content = String::from_utf8(bytes).map_err(|_| ExtractError::NotUtf8 { path })?;
    Ok(match language {
        FileLanguage::TypeScript | FileLanguage::JavaScript => {
            js::extract(rel, &content, 0..content.len())
        }
        FileLanguage::Vue => vue::extract(rel, &content),
        FileLanguage::Php => php::extract(rel, &content),
        FileLanguage::Rust => rust::extract(rel, &content),
        FileLanguage::Go => go::extract(rel, &content),
        FileLanguage::Dart => dart::extract(rel, &content),
        FileLanguage::Svelte => svelte::extract(rel, &content),
        FileLanguage::Astro => astro::extract(rel, &content),
        _ => ExtractionOutput::default(),
    })
}
