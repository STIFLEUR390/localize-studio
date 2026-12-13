use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use localize_domain::{Locale, Project, ProjectConfig, ProjectId};

use crate::config_store::{load_config, save_config};
use crate::error::AppError;

/// Projet ouvert : racine canonique, identité stable et configuration validée.
#[derive(Debug, Clone)]
pub struct ProjectContext {
    pub root: PathBuf,
    pub project: Project,
    pub config: ProjectConfig,
}

#[derive(Debug, Clone)]
pub struct InitOptions {
    pub source_locale: Locale,
    pub target_locales: Vec<Locale>,
    pub force: bool,
}

impl Default for InitOptions {
    fn default() -> Self {
        Self {
            source_locale: Locale::parse("en").expect("en est une locale valide"),
            target_locales: vec![Locale::parse("fr").expect("fr est une locale valide")],
            force: false,
        }
    }
}

/// Modification partielle de la configuration ; seuls les champs fournis changent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigPatch {
    pub source_locale: Option<Locale>,
    pub target_locales: Option<Vec<Locale>>,
    pub forced_includes: Option<Vec<String>>,
    pub excludes: Option<Vec<String>>,
    pub max_file_size: Option<u64>,
}

impl ConfigPatch {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    fn apply(self, config: &mut ProjectConfig) {
        if let Some(value) = self.source_locale {
            config.source_locale = value;
        }
        if let Some(value) = self.target_locales {
            config.target_locales = value;
        }
        if let Some(value) = self.forced_includes {
            config.forced_includes = value;
        }
        if let Some(value) = self.excludes {
            config.excludes = value;
        }
        if let Some(value) = self.max_file_size {
            config.max_file_size = value;
        }
    }
}

/// Identifiant déterministe : même racine canonique → même projet.
pub fn project_id_for_root(root: &Path) -> Result<ProjectId, AppError> {
    let canonical = fs::canonicalize(root).map_err(|_| AppError::RootMissing(root.into()))?;
    let digest = Sha256::digest(canonical.to_string_lossy().as_bytes());
    let short: String = digest.iter().take(8).map(|byte| format!("{byte:02x}")).collect();
    Ok(ProjectId::parse(format!("p_{short}"))?)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

fn context(root: &Path, config: &ProjectConfig) -> Result<ProjectContext, AppError> {
    let root = fs::canonicalize(root).map_err(|_| AppError::RootMissing(root.into()))?;
    let now = now_ms();
    let project = Project {
        id: project_id_for_root(&root)?,
        root_path: root.clone(),
        config_version: config.version,
        created_at: now,
        updated_at: now,
    };
    Ok(ProjectContext {
        root,
        project,
        config: config.clone(),
    })
}

/// Crée `.localize/config.json`. Refuse d'écraser sauf `force`.
pub fn init_project(root: &Path, options: InitOptions) -> Result<ProjectContext, AppError> {
    if !root.is_dir() {
        return Err(AppError::RootMissing(root.into()));
    }
    let config_path = ProjectConfig::config_path(root);
    if config_path.exists() && !options.force {
        return Err(AppError::ConfigExists(config_path));
    }
    let config = ProjectConfig::new(options.source_locale, options.target_locales);
    save_config(root, &config)?;
    context(root, &config)
}

/// Ouvre un projet déjà initialisé.
pub fn open_project(root: &Path) -> Result<ProjectContext, AppError> {
    let config = load_config(root)?;
    context(root, &config)
}

/// Applique un patch, valide et persiste la configuration.
pub fn update_config(root: &Path, patch: ConfigPatch) -> Result<ProjectContext, AppError> {
    let mut config = load_config(root)?;
    patch.apply(&mut config);
    config.validate()?;
    save_config(root, &config)?;
    context(root, &config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_then_open_keeps_identity() {
        let dir = tempfile::tempdir().unwrap();
        let created = init_project(dir.path(), InitOptions::default()).unwrap();
        let opened = open_project(dir.path()).unwrap();
        assert_eq!(created.project.id, opened.project.id);
        assert_eq!(created.config, opened.config);
        assert!(dir.path().join(".localize/config.json").is_file());
    }

    #[test]
    fn init_twice_requires_force() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        assert!(matches!(
            init_project(dir.path(), InitOptions::default()),
            Err(AppError::ConfigExists(_))
        ));
        let forced = InitOptions {
            source_locale: Locale::parse("fr").unwrap(),
            target_locales: vec![Locale::parse("en").unwrap()],
            force: true,
        };
        let context = init_project(dir.path(), forced).unwrap();
        assert_eq!(context.config.source_locale.as_str(), "fr");
    }

    #[test]
    fn patch_updates_only_provided_fields() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        let patch = ConfigPatch {
            target_locales: Some(vec![
                Locale::parse("fr").unwrap(),
                Locale::parse("de").unwrap(),
            ]),
            ..ConfigPatch::default()
        };
        let context = update_config(dir.path(), patch).unwrap();
        assert_eq!(context.config.target_locales.len(), 2);
        assert_eq!(context.config.source_locale.as_str(), "en");
    }

    #[test]
    fn invalid_patch_is_rejected_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        let patch = ConfigPatch {
            target_locales: Some(vec![]),
            ..ConfigPatch::default()
        };
        assert!(update_config(dir.path(), patch).is_err());
        assert_eq!(open_project(dir.path()).unwrap().config.target_locales.len(), 1);
    }

    #[test]
    fn missing_root_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope");
        assert!(matches!(
            init_project(&missing, InitOptions::default()),
            Err(AppError::RootMissing(_))
        ));
    }
}
