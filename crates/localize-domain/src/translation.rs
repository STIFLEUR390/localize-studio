use serde::{Deserialize, Serialize};

use crate::locale::Locale;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub key: String,
    pub source_locale: Locale,
    pub target_locale: Locale,
    pub source_text: String,
    pub context: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptPreview {
    pub system: String,
    pub user: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationSuggestion {
    pub key: String,
    pub locale: Locale,
    pub source_text: String,
    pub suggestion: String,
    pub provider_id: String,
    pub provider_name: String,
    pub model: String,
    pub prompt: PromptPreview,
    pub valid: bool,
    pub issues: Vec<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchResult {
    pub provider_id: String,
    pub locale: Locale,
    pub suggestions: Vec<TranslationSuggestion>,
    pub errors: Vec<String>,
    pub skipped: usize,
}

/// Destination proposée pour une nouvelle clé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestinationSuggestion {
    pub file: String,
    pub key: String,
    pub reason: String,
}
