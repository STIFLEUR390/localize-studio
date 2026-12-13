use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

use localize_domain::{ProjectConfig, CONFIG_RELATIVE_PATH};

use crate::error::AppError;

impl AppError {
    pub(crate) fn io(path: impl Into<std::path::PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

/// Charge et valide `.localize/config.json`.
pub fn load_config(root: &Path) -> Result<ProjectConfig, AppError> {
    let path = root.join(CONFIG_RELATIVE_PATH);
    if !path.is_file() {
        return Err(AppError::ConfigMissing(path));
    }
    let bytes = fs::read(&path).map_err(|error| AppError::io(&path, error))?;
    let config: ProjectConfig =
        serde_json::from_slice(&bytes).map_err(|source| AppError::Json {
            path: path.clone(),
            source,
        })?;
    config.validate()?;
    Ok(config)
}

/// Écrit la configuration de façon atomique (fichier temporaire puis renommage).
pub fn save_config(root: &Path, config: &ProjectConfig) -> Result<(), AppError> {
    config.validate()?;
    let path = root.join(CONFIG_RELATIVE_PATH);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| AppError::io(parent, error))?;
    }
    let mut bytes = serde_json::to_vec_pretty(config).expect("ProjectConfig est sérialisable");
    bytes.push(b'\n');
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &bytes).map_err(|error| AppError::io(&tmp, error))?;
    fs::rename(&tmp, &path).map_err(|error| AppError::io(&path, error))
}

/// Empreinte stable de la configuration : invalide l'index quand elle change.
pub fn config_fingerprint(config: &ProjectConfig) -> String {
    let canonical = serde_json::to_vec(config).expect("ProjectConfig est sérialisable");
    let digest = Sha256::digest(canonical);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::Locale;

    fn config() -> ProjectConfig {
        ProjectConfig::new(
            Locale::parse("en").unwrap(),
            vec![Locale::parse("fr").unwrap()],
        )
    }

    #[test]
    fn round_trips_config() {
        let dir = tempfile::tempdir().unwrap();
        save_config(dir.path(), &config()).unwrap();
        assert_eq!(load_config(dir.path()).unwrap(), config());
        assert!(!dir.path().join(".localize/config.json.tmp").exists());
    }

    #[test]
    fn missing_config_is_explicit() {
        let dir = tempfile::tempdir().unwrap();
        match load_config(dir.path()) {
            Err(AppError::ConfigMissing(_)) => {}
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn fingerprint_tracks_content() {
        let base = config();
        let mut changed = base.clone();
        changed.max_file_size += 1;
        assert_ne!(config_fingerprint(&base), config_fingerprint(&changed));
    }
}
