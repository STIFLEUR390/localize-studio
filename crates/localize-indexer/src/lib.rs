//! Inventaire et hachage des fichiers d'un projet.

mod error;
mod hashing;
mod incremental;
mod inventory;

pub use error::IndexerError;
pub use hashing::hash_file;
pub use incremental::{plan_index, IndexPlan};
pub use inventory::{explain_path, inventory, DEFAULT_IGNORED_DIRS};
