use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExtractError {
    #[error("lecture impossible pour {path} : {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("le fichier {path} n'est pas de l'UTF-8 valide")]
    NotUtf8 { path: PathBuf },
}
