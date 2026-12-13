use std::fs;
use std::path::Path;

use localize_domain::ProviderConfig;

use crate::error::ProviderError;

pub const PROVIDERS_PATH: &str = ".localize/providers.json";

pub fn load_providers(root: &Path) -> Result<Vec<ProviderConfig>, ProviderError> {
    let path = root.join(PROVIDERS_PATH);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(&path).map_err(|source| ProviderError::Io {
        path: path.clone(),
        source,
    })?;
    let providers: Vec<ProviderConfig> =
        serde_json::from_slice(&bytes).map_err(|source| ProviderError::Json {
            path: path.clone(),
            source,
        })?;
    for provider in &providers {
        provider
            .validate()
            .map_err(|error| ProviderError::Invalid(error.to_string()))?;
    }
    Ok(providers)
}

pub fn save_providers(root: &Path, providers: &[ProviderConfig]) -> Result<(), ProviderError> {
    for provider in providers {
        provider
            .validate()
            .map_err(|error| ProviderError::Invalid(error.to_string()))?;
    }
    let path = root.join(PROVIDERS_PATH);
    let mut bytes = serde_json::to_vec_pretty(providers).expect("providers sérialisables");
    bytes.push(b'\n');
    localize_resources::write_atomic_bytes(&path, &bytes, None).map_err(|error| ProviderError::Io {
        path: path.clone(),
        source: std::io::Error::other(error.to_string()),
    })
}

pub fn upsert_provider(
    providers: &mut Vec<ProviderConfig>,
    provider: ProviderConfig,
) -> Result<(), ProviderError> {
    provider
        .validate()
        .map_err(|error| ProviderError::Invalid(error.to_string()))?;
    if let Some(existing) = providers
        .iter_mut()
        .find(|existing| existing.id == provider.id)
    {
        *existing = provider;
    } else {
        providers.push(provider);
    }
    providers.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(())
}

pub fn remove_provider(providers: &mut Vec<ProviderConfig>, id: &str) -> bool {
    let before = providers.len();
    providers.retain(|provider| provider.id != id);
    providers.len() != before
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(id: &str, endpoint: &str) -> ProviderConfig {
        ProviderConfig {
            id: id.into(),
            name: "Test".into(),
            endpoint: endpoint.into(),
            model: "auto".into(),
            api_key_env: "LOCALIZE_TEST_KEY".into(),
            timeout_ms: 10_000,
            max_input_chars: 4_000,
            max_batch_items: 10,
            enabled: true,
        }
    }

    #[test]
    fn round_trips_and_upserts_providers() {
        let dir = tempfile::tempdir().unwrap();
        let mut providers = Vec::new();
        upsert_provider(&mut providers, config("local", "http://127.0.0.1:31415/v1")).unwrap();
        upsert_provider(
            &mut providers,
            config("remote", "https://api.example.com/v1"),
        )
        .unwrap();
        save_providers(dir.path(), &providers).unwrap();
        assert_eq!(load_providers(dir.path()).unwrap(), providers);

        let mut updated = config("local", "http://localhost:10100/v1");
        updated.name = "Local 2".into();
        upsert_provider(&mut providers, updated).unwrap();
        assert_eq!(providers.len(), 2);
        assert_eq!(providers[0].name, "Local 2");
    }

    #[test]
    fn rejects_insecure_remote_endpoints() {
        let dir = tempfile::tempdir().unwrap();
        let provider = config("bad", "http://api.example.com/v1");
        assert!(save_providers(dir.path(), &[provider]).is_err());
    }

    #[test]
    fn removes_a_provider() {
        let mut providers = vec![
            config("a", "https://api.example.com/v1"),
            config("b", "https://api.example.com/v1"),
        ];
        assert!(remove_provider(&mut providers, "a"));
        assert_eq!(providers.len(), 1);
    }
}
