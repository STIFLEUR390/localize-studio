use std::path::PathBuf;

use thiserror::Error;

use localize_domain::DomainError;
use localize_indexer::IndexerError;
use localize_storage::StorageError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("aucune configuration trouvée : {0} (lancez `localize init`)")]
    ConfigMissing(PathBuf),
    #[error("une configuration existe déjà : {0} (utilisez --force pour l'écraser)")]
    ConfigExists(PathBuf),
    #[error("chemin introuvable : {0}")]
    RootMissing(PathBuf),
    #[error("périmètre invalide : {0}")]
    InvalidScope(String),
    #[error("lecture/écriture impossible pour {path} : {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("JSON invalide dans {path} : {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("inventaire : {0}")]
    Indexer(#[from] IndexerError),
    #[error("stockage : {0}")]
    Storage(#[from] StorageError),
}
