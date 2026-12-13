use serde::{Deserialize, Serialize};

use crate::error::DomainError;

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
        let parsed = url::Url::parse(endpoint).map_err(|_| {
            DomainError::InvalidConfig(format!("endpoint URL invalide : {endpoint}"))
        })?;
        if parsed.username() != "" || parsed.password().is_some() {
            return Err(DomainError::InvalidConfig(
                "les identifiants dans l'URL du provider sont interdits".into(),
            ));
        }
        let local = matches!(
            parsed.host_str(),
            Some("localhost" | "127.0.0.1" | "::1" | "[::1]")
        );
        let secure = parsed.scheme() == "https" || (parsed.scheme() == "http" && local);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(endpoint: &str) -> ProviderConfig {
        ProviderConfig {
            id: "test".into(),
            name: "Test".into(),
            endpoint: endpoint.into(),
            model: "auto".into(),
            api_key_env: "LOCALIZE_TEST_KEY".into(),
            timeout_ms: 10_000,
            max_input_chars: 1_000,
            max_batch_items: 5,
            enabled: true,
        }
    }

    #[test]
    fn accepts_https_and_true_localhost_http() {
        for endpoint in [
            "https://api.example.com/v1",
            "http://localhost:10100/v1",
            "http://127.0.0.1:31415/v1",
            "http://[::1]:8080/v1",
        ] {
            assert!(provider(endpoint).validate().is_ok(), "{endpoint}");
        }
    }

    #[test]
    fn rejects_tricky_hosts_and_remote_http() {
        for endpoint in [
            "http://api.example.com/v1",
            "http://127.0.0.1.evil.com/v1",
            "http://localhost.evil.com/v1",
            "http://127.0.0.1@evil.com/v1",
            "http://user:pass@127.0.0.1/v1",
            "ftp://127.0.0.1/v1",
        ] {
            assert!(provider(endpoint).validate().is_err(), "{endpoint}");
        }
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
