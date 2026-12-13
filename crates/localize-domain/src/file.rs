use std::path::Path;

use serde::{Deserialize, Serialize};

/// Nature d'un fichier pour la localisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    Source,
    Resource,
    Documentation,
    Configuration,
    Other,
}

/// Langage ou format détecté à partir du chemin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileLanguage {
    TypeScript,
    JavaScript,
    Vue,
    Svelte,
    Astro,
    Php,
    Rust,
    Go,
    Dart,
    Json,
    Yaml,
    Po,
    Arb,
    Markdown,
    Toml,
    Other,
}

impl FileLanguage {
    pub fn from_path(path: &Path) -> Self {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match extension.as_str() {
            "ts" | "tsx" | "mts" | "cts" => Self::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Self::JavaScript,
            "vue" => Self::Vue,
            "svelte" => Self::Svelte,
            "astro" => Self::Astro,
            "php" => Self::Php,
            "rs" => Self::Rust,
            "go" => Self::Go,
            "dart" => Self::Dart,
            "json" => Self::Json,
            "yaml" | "yml" => Self::Yaml,
            "po" | "pot" => Self::Po,
            "arb" => Self::Arb,
            "md" | "mdx" => Self::Markdown,
            "toml" => Self::Toml,
            _ => Self::Other,
        }
    }
}

impl FileKind {
    /// Heuristique de la phase 1 ; les extracteurs affineront la classification.
    pub fn from_path(path: &Path) -> Self {
        let language = FileLanguage::from_path(path);
        let lower = path.to_string_lossy().to_ascii_lowercase();
        let in_resource_dir = ["locales/", "locale/", "lang/", "i18n/", "translations/"]
            .iter()
            .any(|dir| lower.contains(dir));
        match language {
            FileLanguage::Po | FileLanguage::Arb => Self::Resource,
            FileLanguage::Json | FileLanguage::Yaml if in_resource_dir => Self::Resource,
            FileLanguage::Json => Self::Configuration,
            FileLanguage::Yaml | FileLanguage::Toml => Self::Configuration,
            FileLanguage::Markdown => Self::Documentation,
            FileLanguage::Other => Self::Other,
            _ => Self::Source,
        }
    }
}

/// Fichier indexé : position, métadonnées et hash du contenu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    /// Chemin relatif à la racine du projet, séparateurs `/`.
    pub path: String,
    pub kind: FileKind,
    pub language: FileLanguage,
    pub size: u64,
    pub content_hash: String,
    pub last_indexed_at: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_languages() {
        assert_eq!(
            FileLanguage::from_path(Path::new("src/App.tsx")),
            FileLanguage::TypeScript
        );
        assert_eq!(
            FileLanguage::from_path(Path::new("lang/fr.json")),
            FileLanguage::Json
        );
        assert_eq!(
            FileLanguage::from_path(Path::new("src/main.rs")),
            FileLanguage::Rust
        );
    }

    #[test]
    fn classifies_resources() {
        assert_eq!(
            FileKind::from_path(Path::new("locales/fr/common.json")),
            FileKind::Resource
        );
        assert_eq!(
            FileKind::from_path(Path::new("package.json")),
            FileKind::Configuration
        );
        assert_eq!(
            FileKind::from_path(Path::new("README.md")),
            FileKind::Documentation
        );
    }
}
