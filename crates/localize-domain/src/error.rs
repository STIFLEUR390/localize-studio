use thiserror::Error;

/// Erreur de validation d'une entité ou d'une configuration.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("locale invalide : {0}")]
    InvalidLocale(String),
    #[error("configuration invalide : {0}")]
    InvalidConfig(String),
    #[error("identifiant invalide : {0}")]
    InvalidId(String),
}
