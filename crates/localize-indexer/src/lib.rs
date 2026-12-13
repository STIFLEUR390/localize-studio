//! Inventaire et hachage des fichiers d'un projet.

mod error;
mod inventory;

pub use error::IndexerError;
pub use inventory::{explain_path, inventory, DEFAULT_IGNORED_DIRS};
