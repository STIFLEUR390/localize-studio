use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("lecture/écriture impossible pour {path} : {source}")]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("JSON invalide dans {path} : {source}")]
    Json {
        path: std::path::PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("configuration de provider invalide : {0}")]
    Invalid(String),
    #[error("variable d'environnement absente : {0}")]
    MissingKey(String),
    #[error("entrée trop longue : {size} caractères (limite {limit})")]
    InputTooLarge { size: usize, limit: usize },
    #[error("erreur HTTP : {0}")]
    Http(String),
    #[error("le provider a répondu {code} : {message}")]
    Status { code: u16, message: String },
    #[error("réponse de provider inattendue : {0}")]
    Response(String),
}
