use serde::{Deserialize, Serialize};

use crate::locale::Locale;

/// Position dans un fichier source (ligne et colonne à 1, offsets en octets).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpan {
    pub line: u32,
    pub column: u32,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateKind {
    /// Chaîne passée à une fonction i18n reconnue.
    I18nCall,
    /// Texte en dur qui devrait probablement être traduit.
    HardcodedText,
    /// Clé i18n construite dynamiquement (interpolation).
    DynamicKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StringCandidate {
    pub file: String,
    pub text: String,
    pub kind: CandidateKind,
    /// 0-100 : heuristique explicite, jamais une vérité métier.
    pub confidence: u8,
    pub span: SourceSpan,
}

/// Appel i18n détecté, avant résolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyUsage {
    pub key: String,
    pub call: String,
    pub file: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageStatus {
    Resolved,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedUsage {
    pub key: String,
    pub call: String,
    pub file: String,
    pub span: SourceSpan,
    pub status: UsageStatus,
}

/// Clé de ressource lue dans un fichier de traduction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceKey {
    pub key: String,
    pub locale: Locale,
    pub value: String,
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocaleCoverage {
    pub locale: Locale,
    pub keys: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageStats {
    pub files_analyzed: u64,
    pub files_skipped: u64,
    pub hardcoded: u64,
    pub i18n_calls: u64,
    pub resolved_usages: u64,
    pub missing_usages: u64,
    pub keys_used: u64,
    pub orphan_keys: u64,
    pub resource_keys: u64,
    pub locales: Vec<LocaleCoverage>,
}

/// Résultat complet d'une analyse de projet, persisté en JSON par l'index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionReport {
    pub generated_at: i64,
    pub candidates: Vec<StringCandidate>,
    pub usages: Vec<ResolvedUsage>,
    pub resources: Vec<ResourceKey>,
    pub coverage: CoverageStats,
    pub errors: Vec<String>,
}
