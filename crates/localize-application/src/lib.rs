//! Cas d'usage applicatifs partagés par le CLI, le desktop et le futur adaptateur MCP.
//!
//! La couche ne connaît que les entités du domaine et les fichiers du projet ;
//! elle ne contient ni SQL ni code d'interface.

mod batch;
mod codemod;
mod config_store;
mod context;
mod error;
mod extraction;
mod indexing;
mod memory;
mod project;
mod providers;
mod qa;
mod qa_rules;
mod share;
mod time;
mod translation;
mod workspace;
mod writer;

pub use batch::{list_batches, resume_batch, start_batch};
pub use codemod::{apply_codemod, preview_codemod, CodemodApplied, CodemodPlan};
pub use config_store::config_fingerprint;
pub use context::{
    add_glossary_term, glossary, load_project_profile, refresh_project_profile,
    remove_glossary_term, save_project_profile,
};
pub use error::AppError;
pub use extraction::scan_report;
pub use indexing::{explain_ignore, project_status, run_index, RunIndexOptions, StatusView};
pub use memory::{add_memory_entry, approve_memory, memory, search_memory};
pub use project::{
    init_project, open_project, project_id_for_root, update_config, ConfigPatch, InitOptions,
    ProjectContext,
};
pub use providers::{delete_provider, providers, save_provider, test_provider};
pub use qa::validate_project;
pub use qa_rules::{add_qa_rule, qa_rules, remove_qa_rule};
pub use share::{export_share, import_share, ShareBundle, ShareStats};
pub use translation::{suggest_destination, translate_batch, translate_string, translation_prompt};
pub use workspace::{
    project_report, workspace_add, workspace_projects, workspace_remove, workspace_report,
    WorkspaceProject, WorkspaceReport, WorkspaceStore,
};
pub use writer::{apply_change, preview_change, resolve_project_file, rollback_change};
