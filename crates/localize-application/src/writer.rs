use std::path::{Path, PathBuf};

use localize_writer::{ApplyResult, ChangePlan, WriterError};

use crate::error::AppError;
use crate::project::open_project;

/// Prépare un changement sans écrire.
pub fn preview_change(
    root: &Path,
    file: &Path,
    key: &str,
    value: &str,
) -> Result<ChangePlan, AppError> {
    let context = open_project(root)?;
    Ok(localize_writer::build_plan(
        &context.root,
        file,
        key,
        value,
    )?)
}

/// Applique si le hash fourni correspond toujours au fichier.
pub fn apply_change(
    root: &Path,
    file: &Path,
    key: &str,
    value: &str,
    expected_hash: &str,
) -> Result<ApplyResult, AppError> {
    let context = open_project(root)?;
    let plan = localize_writer::build_plan(&context.root, file, key, value)?;
    if plan.precondition_hash != expected_hash {
        return Err(AppError::Writer(WriterError::StaleFile {
            path: file.to_path_buf(),
            expected: expected_hash.to_string(),
            actual: plan.precondition_hash,
        }));
    }
    Ok(localize_writer::apply_plan(&context.root, &plan)?)
}

pub fn rollback_change(root: &Path, backup: &str, file: &Path) -> Result<(), AppError> {
    let context = open_project(root)?;
    Ok(localize_writer::rollback(&context.root, backup, file)?)
}

/// Résout un chemin de ressource confiné au projet.
pub fn resolve_project_file(root: &Path, file: &Path) -> Result<PathBuf, AppError> {
    let context = open_project(root)?;
    Ok(localize_writer::resolve_project_path(&context.root, file)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};
    use std::fs;

    #[test]
    fn preview_apply_and_rollback_through_the_application() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        fs::create_dir_all(dir.path().join("locales")).unwrap();
        let file = dir.path().join("locales/fr.json");
        fs::write(&file, "{\"home\":{\"title\":\"Accueil\"}}\n").unwrap();

        let plan = preview_change(
            dir.path(),
            Path::new("locales/fr.json"),
            "home.title",
            "Bienvenue",
        )
        .unwrap();
        assert!(apply_change(
            dir.path(),
            Path::new("locales/fr.json"),
            "home.title",
            "Bienvenue",
            "deadbeef"
        )
        .is_err());

        let result = apply_change(
            dir.path(),
            Path::new("locales/fr.json"),
            "home.title",
            "Bienvenue",
            &plan.precondition_hash,
        )
        .unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("Bienvenue"));

        rollback_change(
            dir.path(),
            &result.backup_path,
            Path::new("locales/fr.json"),
        )
        .unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("Accueil"));
    }
}
