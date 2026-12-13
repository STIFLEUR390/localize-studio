//! Types métier partagés par le CLI, le desktop et les futurs adaptateurs MCP.
//!
//! Aucune dépendance à l'interface, au stockage ou à un provider IA : uniquement
//! les entités, valeurs et invariants de la localisation.

mod config;
mod context;
mod error;
mod extraction;
mod file;
mod index;
mod inventory;
mod issue;
mod locale;
mod pro;
mod project;
mod provider;
mod translation;

pub use config::{ProjectConfig, CONFIG_RELATIVE_PATH, INDEX_RELATIVE_PATH};
pub use context::{Evidence, GlossaryTerm, ProjectProfile};
pub use error::DomainError;
pub use extraction::{
    CandidateKind, CoverageStats, ExtractionReport, KeyUsage, LocaleCoverage, ResolvedUsage,
    ResourceKey, SourceSpan, StringCandidate, UsageStatus,
};
pub use file::{FileKind, FileLanguage, FileRecord};
pub use index::{IndexReport, IndexSummary};
pub use inventory::{EntryStatus, ExclusionReason, InventoryEntry, InventoryReport};
pub use issue::{Issue, Severity};
pub use locale::Locale;
pub use pro::{
    CustomQaRule, JobItem, JobItemStatus, JobStatus, MemoryHit, RuleCheck, TranslationJob,
    TranslationMemoryEntry,
};
pub use project::{Project, ProjectId};
pub use provider::{ProviderConfig, ProviderTest};
pub use translation::{
    BatchResult, DestinationSuggestion, PromptPreview, TranslationRequest, TranslationSuggestion,
};
