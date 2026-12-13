use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::DomainError;
use crate::locale::Locale;

/// Configuration versionnée, stockée à la racine du projet.
pub const CONFIG_RELATIVE_PATH: &str = ".localize/config.json";
/// Index SQLite local, jamais partagé entre projets.
pub const INDEX_RELATIVE_PATH: &str = ".localize/index.sqlite";

const DEFAULT_MAX_FILE_SIZE: u64 = 1_048_576;
const DEFAULT_MAX_ENTRIES: u64 = 200_000;
const DEFAULT_MAX_DEPTH: u32 = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub version: u32,
    pub source_locale: Locale,
    pub target_locales: Vec<Locale>,
    /// Globs analysés même s'ils sont exclus par `.gitignore` ou `.localizeignore`.
    #[serde(default)]
    pub forced_includes: Vec<String>,
    /// Globs supplémentaires exclus, en plus des fichiers d'ignore.
    #[serde(default)]
    pub excludes: Vec<String>,
    #[serde(default = "default_max_file_size")]
    pub max_file_size: u64,
    /// Limite de sécurité du nombre de chemins visités.
    #[serde(default = "default_max_entries")]
    pub max_entries: u64,
    /// Limite de sécurité de profondeur de répertoires.
    #[serde(default = "default_max_depth")]
    pub max_depth: u32,
}

fn default_max_file_size() -> u64 {
    DEFAULT_MAX_FILE_SIZE
}

fn default_max_entries() -> u64 {
    DEFAULT_MAX_ENTRIES
}

fn default_max_depth() -> u32 {
    DEFAULT_MAX_DEPTH
}

impl ProjectConfig {
    pub const CURRENT_VERSION: u32 = 1;

    pub fn new(source_locale: Locale, target_locales: Vec<Locale>) -> Self {
        Self {
            version: Self::CURRENT_VERSION,
            source_locale,
            target_locales,
            forced_includes: Vec::new(),
            excludes: Vec::new(),
            max_file_size: DEFAULT_MAX_FILE_SIZE,
            max_entries: DEFAULT_MAX_ENTRIES,
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }

    /// Valide les invariants indépendants du système de fichiers.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.version != Self::CURRENT_VERSION {
            return Err(DomainError::InvalidConfig(format!(
                "version de configuration {} non supportée (attendu {})",
                self.version,
                Self::CURRENT_VERSION
            )));
        }
        if self.target_locales.is_empty() {
            return Err(DomainError::InvalidConfig(
                "au moins une locale cible est requise".into(),
            ));
        }
        if self.target_locales.contains(&self.source_locale) {
            return Err(DomainError::InvalidConfig(format!(
                "la locale source {} ne peut pas être aussi cible",
                self.source_locale
            )));
        }
        let mut seen = std::collections::BTreeSet::new();
        for locale in &self.target_locales {
            if !seen.insert(locale) {
                return Err(DomainError::InvalidConfig(format!(
                    "locale cible dupliquée : {locale}"
                )));
            }
        }
        for pattern in self.forced_includes.iter().chain(&self.excludes) {
            if pattern.trim().is_empty() {
                return Err(DomainError::InvalidConfig(
                    "un glob d'inclusion/exclusion est vide".into(),
                ));
            }
        }
        if self.max_file_size == 0 {
            return Err(DomainError::InvalidConfig(
                "max_file_size doit être supérieur à 0".into(),
            ));
        }
        if self.max_entries == 0 {
            return Err(DomainError::InvalidConfig(
                "max_entries doit être supérieur à 0".into(),
            ));
        }
        if self.max_depth == 0 || self.max_depth > 256 {
            return Err(DomainError::InvalidConfig(
                "max_depth doit être entre 1 et 256".into(),
            ));
        }
        Ok(())
    }

    pub fn config_path(root: &std::path::Path) -> PathBuf {
        root.join(CONFIG_RELATIVE_PATH)
    }

    pub fn index_path(root: &std::path::Path) -> PathBuf {
        root.join(INDEX_RELATIVE_PATH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ProjectConfig {
        ProjectConfig::new("en".parse().unwrap(), vec!["fr".parse().unwrap()])
    }

    #[test]
    fn default_config_is_valid() {
        assert!(config().validate().is_ok());
    }

    #[test]
    fn source_locale_cannot_be_a_target() {
        let mut config = config();
        config.target_locales.push("en".parse().unwrap());
        assert!(config.validate().is_err());
    }

    #[test]
    fn duplicate_targets_are_rejected() {
        let mut config = config();
        config.target_locales.push("fr".parse().unwrap());
        assert!(config.validate().is_err());
    }

    #[test]
    fn empty_glob_is_rejected() {
        let mut config = config();
        config.forced_includes.push("  ".into());
        assert!(config.validate().is_err());
    }
}
