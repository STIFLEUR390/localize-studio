//! Persistance locale SQLite : projets, fichiers, exécutions d'index et graphe.

mod database;
mod error;
mod extraction;
mod files;
mod jobs;
mod migrations;
mod projects;
mod runs;

pub use database::Database;
pub use error::StorageError;
pub use extraction::ExtractionRepository;
pub use files::FileRepository;
pub use jobs::JobRepository;
pub use projects::{ProjectRecord, ProjectRepository};
pub use runs::{IndexRunRecord, IndexRunRepository};
