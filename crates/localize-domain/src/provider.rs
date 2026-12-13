use serde::{Deserialize, Serialize};

use crate::error::DomainError;

const LOCAL_HOSTS: &[&str] = &["localhost", "127.0.0.1", "::1", "[::1]"];

/// Provider IA configuré explicitement. Le secret n'est **jamais** stocké ici :
/// seule la variable d'environnement qui le contient est référencée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub model: String,
    pub api_key_env: String,
    pub timeout_ms: u64,
    pub max_input_chars: usize,
    pub max_batch_items: usize,
    pub enabled: bool,
}

impl ProviderConfig {
    pub fn validate(&self) -> Result<(), DomainError> {
        let id_valid = !self.id.is_empty()
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
        if !id_valid {
            return Err(DomainError::InvalidConfig(format!(
                "identifiant de provider invalide : {}",
                self.id
            )));
        }
        if self.name.trim().is_empty() || self.model.trim().is_empty() {
            return Err(DomainError::InvalidConfig(
                "nom et modèle du provider requis".into(),
            ));
        }
        if self.api_key_env.trim().is_empty() {
            return Err(DomainError::InvalidConfig(
                "variable d'environnement de la clé requise".into(),
            ));
        }
        let endpoint = self.endpoint.trim();
        let secure = endpoint.starts_with("https://")
            || (endpoint.starts_with("http://")
                && LOCAL_HOSTS
                    .iter()
                    .any(|host| endpoint.contains(&format!("//{host}"))));
        if !secure {
            return Err(DomainError::InvalidConfig(
                "endpoint en HTTPS requis (HTTP toléré uniquement sur localhost)".into(),
            ));
        }
        if !(1_000..=120_000).contains(&self.timeout_ms) {
            return Err(DomainError::InvalidConfig(
                "timeout_ms doit être entre 1000 et 120000".into(),
            ));
        }
        if !(1..=100_000).contains(&self.max_input_chars) {
            return Err(DomainError::InvalidConfig(
                "max_input_chars doit être entre 1 et 100000".into(),
            ));
        }
        if !(1..=500).contains(&self.max_batch_items) {
            return Err(DomainError::InvalidConfig(
                "max_batch_items doit être entre 1 et 500".into(),
            ));
        }
        Ok(())
    }
}

/// Résultat d'un test de connexion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderTest {
    pub ok: bool,
    pub latency_ms: u64,
    pub provider_id: String,
    pub model: String,
    pub message: String,
}
