use serde::{Deserialize, Serialize};

use crate::locale::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobItemStatus {
    Pending,
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobItem {
    pub key: String,
    pub source_text: String,
    pub status: JobItemStatus,
    pub suggestion: Option<String>,
    pub provider: Option<String>,
    pub issues: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationJob {
    pub id: String,
    pub provider_id: String,
    pub target_locale: Locale,
    pub status: JobStatus,
    pub created_at: i64,
    pub updated_at: i64,
    pub items: Vec<JobItem>,
}

impl TranslationJob {
    pub fn total(&self) -> usize {
        self.items.len()
    }

    pub fn completed(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.status == JobItemStatus::Done)
            .count()
    }

    pub fn failed(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.status == JobItemStatus::Failed)
            .count()
    }

    pub fn pending(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.status == JobItemStatus::Pending)
            .count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationMemoryEntry {
    pub source_locale: Locale,
    pub target_locale: Locale,
    pub source_text: String,
    pub target_text: String,
    pub key: Option<String>,
    pub provider: Option<String>,
    pub approved_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryHit {
    pub entry: TranslationMemoryEntry,
    /// 0-100, exact ou similarité par mots.
    pub score: u8,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RuleCheck {
    /// La valeur doit correspondre (ou ne pas correspondre) à une regex.
    Regex { pattern: String, must_match: bool },
    Length {
        min: Option<usize>,
        max: Option<usize>,
    },
    /// La valeur doit contenir ce texte (terminologie imposée).
    Contains { text: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomQaRule {
    pub id: String,
    pub message: String,
    pub severity: crate::issue::Severity,
    #[serde(default)]
    pub locale: Option<Locale>,
    /// Filtre optionnel sur la clé (regex).
    #[serde(default)]
    pub key_pattern: Option<String>,
    pub check: RuleCheck,
}
