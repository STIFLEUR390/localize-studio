use std::path::Path;

use localize_domain::{ProviderConfig, ProviderTest};
use localize_providers::{HttpProvider, Provider, ProviderError};

use crate::error::AppError;
use crate::project::open_project;

pub fn providers(root: &Path) -> Result<Vec<ProviderConfig>, AppError> {
    let context = open_project(root)?;
    Ok(localize_providers::load_providers(&context.root)?)
}

pub fn save_provider(root: &Path, config: ProviderConfig) -> Result<Vec<ProviderConfig>, AppError> {
    let context = open_project(root)?;
    let mut providers = localize_providers::load_providers(&context.root)?;
    localize_providers::upsert_provider(&mut providers, config)?;
    localize_providers::save_providers(&context.root, &providers)?;
    Ok(providers)
}

pub fn delete_provider(root: &Path, id: &str) -> Result<Vec<ProviderConfig>, AppError> {
    let context = open_project(root)?;
    let mut providers = localize_providers::load_providers(&context.root)?;
    localize_providers::remove_provider(&mut providers, id);
    localize_providers::save_providers(&context.root, &providers)?;
    Ok(providers)
}

pub fn test_provider(root: &Path, id: &str) -> Result<ProviderTest, AppError> {
    let config = find_provider(root, id)?;
    let provider = HttpProvider::new(config)?;
    Ok(provider.test()?)
}

pub(crate) fn find_provider(root: &Path, id: &str) -> Result<ProviderConfig, AppError> {
    let context = open_project(root)?;
    localize_providers::load_providers(&context.root)?
        .into_iter()
        .find(|provider| provider.id == id && provider.enabled)
        .ok_or_else(|| {
            AppError::Provider(ProviderError::Invalid(format!(
                "provider actif introuvable : {id}"
            )))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};

    fn config(id: &str) -> ProviderConfig {
        ProviderConfig {
            id: id.into(),
            name: "Local test".into(),
            endpoint: "http://127.0.0.1:31415/v1".into(),
            model: "auto".into(),
            api_key_env: "LOCALIZE_TEST_KEY".into(),
            timeout_ms: 5_000,
            max_input_chars: 4_000,
            max_batch_items: 3,
            enabled: true,
        }
    }

    #[test]
    fn saves_lists_and_deletes_providers() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        assert!(providers(dir.path()).unwrap().is_empty());
        save_provider(dir.path(), config("local")).unwrap();
        assert_eq!(providers(dir.path()).unwrap().len(), 1);
        delete_provider(dir.path(), "local").unwrap();
        assert!(providers(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn unknown_provider_is_explicit() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        assert!(test_provider(dir.path(), "absent").is_err());
    }
}
