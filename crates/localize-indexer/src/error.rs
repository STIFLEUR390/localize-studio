use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum IndexerError {
    #[error("racine introuvable : {0}")]
    RootMissing(PathBuf),
    #[error("lecture impossible pour {path} : {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("glob invalide `{pattern}` : {source}")]
    Glob {
        pattern: String,
        #[source]
        source: globset::Error,
    },
    #[error("fichier d'ignore invalide {path} : {source}")]
    Ignore {
        path: PathBuf,
        #[source]
        source: ignore::Error,
    },
    #[error("chemin introuvable : {0}")]
    PathMissing(PathBuf),
    #[error("limite de sécurité atteinte : {kind} ({limit})")]
    LimitExceeded { kind: String, limit: u64 },
}
