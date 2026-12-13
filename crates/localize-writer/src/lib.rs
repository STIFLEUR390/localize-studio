//! Écriture sûre des ressources : plan, diff, précondition de hash, sauvegarde
//! et rollback. Aucune écriture sans plan explicite.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use localize_resources::{hash_bytes, ResourceDocument};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WriterError {
    #[error("lecture/écriture impossible pour {path} : {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Resource(#[from] localize_resources::ResourceError),
    #[error("chemin hors du projet : {0}")]
    OutsideRoot(PathBuf),
    #[error("fichier introuvable : {0}")]
    MissingFile(PathBuf),
    #[error("le fichier {path} a changé (attendu {expected}, actuel {actual})")]
    StaleFile {
        path: PathBuf,
        expected: String,
        actual: String,
    },
    #[error("sauvegarde invalide : {0}")]
    InvalidBackup(PathBuf),
}

/// Changement proposé, appliqué seulement si le hash du fichier correspond.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangePlan {
    /// Chemin relatif à la racine du projet, séparateurs `/`.
    pub file: String,
    pub key: String,
    pub old_value: Option<String>,
    pub new_value: String,
    pub precondition_hash: String,
    pub diff: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyResult {
    /// Sauvegarde relative à la racine, restaurable par `rollback`.
    pub backup_path: String,
    pub file_hash: String,
}

pub fn build_plan(
    root: &Path,
    file: &Path,
    key: &str,
    value: &str,
) -> Result<ChangePlan, WriterError> {
    let root = fs::canonicalize(root).map_err(|source| WriterError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let path = resolve_inside(&root, file)?;
    if !path.is_file() {
        return Err(WriterError::MissingFile(path));
    }
    let bytes = fs::read(&path).map_err(|source| WriterError::Io {
        path: path.clone(),
        source,
    })?;
    let hash = hash_bytes(&bytes);
    let mut document = ResourceDocument::parse(&path, &String::from_utf8_lossy(&bytes))?;
    let old_value = document.get(key).map(ToString::to_string);
    document.set(key, value)?;
    let before = String::from_utf8_lossy(&bytes);
    let after = document.to_json();
    Ok(ChangePlan {
        file: relative(&root, &path),
        key: key.to_string(),
        old_value,
        new_value: value.to_string(),
        precondition_hash: hash,
        diff: unified_diff(&relative(&root, &path), &before, &after),
        created_at: now_ms(),
    })
}

pub fn apply_plan(root: &Path, plan: &ChangePlan) -> Result<ApplyResult, WriterError> {
    let root = fs::canonicalize(root).map_err(|source| WriterError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let path = resolve_inside(&root, Path::new(&plan.file))?;
    if !path.is_file() {
        return Err(WriterError::MissingFile(path));
    }
    let bytes = fs::read(&path).map_err(|source| WriterError::Io {
        path: path.clone(),
        source,
    })?;
    let actual = hash_bytes(&bytes);
    if actual != plan.precondition_hash {
        return Err(WriterError::StaleFile {
            path,
            expected: plan.precondition_hash.clone(),
            actual,
        });
    }
    let backup = write_backup(&root, &path, &bytes)?;
    let mut document = ResourceDocument::parse(&path, &String::from_utf8_lossy(&bytes))?;
    document.set(&plan.key, &plan.new_value)?;
    document.write_atomic(Some(&plan.precondition_hash))?;
    let new_bytes = fs::read(&path).map_err(|source| WriterError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(ApplyResult {
        backup_path: backup,
        file_hash: hash_bytes(&new_bytes),
    })
}

/// Restaure une sauvegarde créée par `apply_plan`.
pub fn rollback(root: &Path, backup_path: &str, file: &Path) -> Result<(), WriterError> {
    let root = fs::canonicalize(root).map_err(|source| WriterError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let backup = root.join(backup_path);
    let backup = fs::canonicalize(&backup).map_err(|_| WriterError::InvalidBackup(backup))?;
    let backups_dir = root.join(".localize/backups");
    if !backup.starts_with(&backups_dir) {
        return Err(WriterError::InvalidBackup(backup));
    }
    let bytes = fs::read(&backup).map_err(|source| WriterError::Io {
        path: backup.clone(),
        source,
    })?;
    let target = resolve_inside(&root, file)?;
    localize_resources::write_atomic_bytes(&target, &bytes, None)?;
    Ok(())
}

/// Canonicalise et vérifie qu'un chemin reste sous la racine du projet.
pub fn resolve_project_path(root: &Path, file: &Path) -> Result<PathBuf, WriterError> {
    resolve_inside(root, file)
}

fn write_backup(root: &Path, path: &Path, bytes: &[u8]) -> Result<String, WriterError> {
    let directory = root.join(".localize/backups");
    fs::create_dir_all(&directory).map_err(|source| WriterError::Io {
        path: directory.clone(),
        source,
    })?;
    let relative_path = relative(root, path);
    let name = format!("{}-{}", now_ms(), relative_path.replace(['/', '\\'], "_"));
    let backup = directory.join(name);
    fs::write(&backup, bytes).map_err(|source| WriterError::Io {
        path: backup.clone(),
        source,
    })?;
    Ok(relative(root, &backup))
}

/// Canonicalise et refuse tout chemin hors du projet.
fn resolve_inside(root: &Path, file: &Path) -> Result<PathBuf, WriterError> {
    let root = fs::canonicalize(root).map_err(|source| WriterError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let candidate = if file.is_absolute() {
        file.to_path_buf()
    } else {
        root.join(file)
    };
    let resolved = if candidate.exists() {
        fs::canonicalize(&candidate).map_err(|source| WriterError::Io {
            path: candidate,
            source,
        })?
    } else {
        let parent = candidate.parent().unwrap_or(&root);
        let parent = fs::canonicalize(parent).map_err(|source| WriterError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
        parent.join(candidate.file_name().unwrap_or_default())
    };
    if !resolved.starts_with(&root) {
        return Err(WriterError::OutsideRoot(resolved));
    }
    Ok(resolved)
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

/// Diff unifié minimal : préfixe/suffixe communs et 3 lignes de contexte.
pub fn unified_diff(file: &str, before: &str, after: &str) -> String {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();
    let min = old.len().min(new.len());
    let mut prefix = 0;
    while prefix < min && old[prefix] == new[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < min - prefix && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix] {
        suffix += 1;
    }
    let context_start = prefix.saturating_sub(3);
    let old_end = (old.len() - suffix).min(old.len());
    let new_end = (new.len() - suffix).min(new.len());
    let context_end_old = (old_end + 3).min(old.len());
    let context_end_new = (new_end + 3).min(new.len());

    let mut diff = format!("--- a/{file}\n+++ b/{file}\n");
    diff.push_str(&format!(
        "@@ -{},{} +{},{} @@\n",
        context_start + 1,
        context_end_old - context_start,
        context_start + 1,
        context_end_new - context_start
    ));
    for line in &old[context_start..prefix] {
        diff.push_str(&format!(" {line}\n"));
    }
    for line in &old[prefix..old_end] {
        diff.push_str(&format!("-{line}\n"));
    }
    for line in &new[prefix..new_end] {
        diff.push_str(&format!("+{line}\n"));
    }
    for line in &old[old_end..context_end_old] {
        diff.push_str(&format!(" {line}\n"));
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("locales")).unwrap();
        fs::write(
            dir.path().join("locales/fr.json"),
            "{\n  \"home\": {\n    \"title\": \"Accueil\"\n  }\n}\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn builds_a_plan_with_a_diff_and_hash() {
        let dir = project();
        let plan = build_plan(
            dir.path(),
            Path::new("locales/fr.json"),
            "home.title",
            "Bienvenue",
        )
        .unwrap();
        assert_eq!(plan.old_value.as_deref(), Some("Accueil"));
        assert_eq!(plan.new_value, "Bienvenue");
        assert!(plan.diff.contains("-    \"title\": \"Accueil\""));
        assert!(plan.diff.contains("+    \"title\": \"Bienvenue\""));
        assert_eq!(plan.precondition_hash.len(), 64);
        // Le plan ne modifie rien.
        assert!(fs::read_to_string(dir.path().join("locales/fr.json"))
            .unwrap()
            .contains("Accueil"));
    }

    #[test]
    fn applies_and_rolls_back() {
        let dir = project();
        let original = fs::read_to_string(dir.path().join("locales/fr.json")).unwrap();
        let plan = build_plan(
            dir.path(),
            Path::new("locales/fr.json"),
            "home.title",
            "Bienvenue",
        )
        .unwrap();

        let result = apply_plan(dir.path(), &plan).unwrap();
        assert!(fs::read_to_string(dir.path().join("locales/fr.json"))
            .unwrap()
            .contains("Bienvenue"));
        assert!(dir.path().join(&result.backup_path).is_file());

        rollback(
            dir.path(),
            &result.backup_path,
            Path::new("locales/fr.json"),
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("locales/fr.json")).unwrap(),
            original
        );
    }

    #[test]
    fn refuses_a_stale_plan() {
        let dir = project();
        let plan = build_plan(
            dir.path(),
            Path::new("locales/fr.json"),
            "home.title",
            "Bienvenue",
        )
        .unwrap();
        fs::write(dir.path().join("locales/fr.json"), "{\"home\":{}}\n").unwrap();
        assert!(matches!(
            apply_plan(dir.path(), &plan),
            Err(WriterError::StaleFile { .. })
        ));
    }

    #[test]
    fn refuses_paths_outside_the_project() {
        let dir = project();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("fr.json"), "{\"a\":\"b\"}\n").unwrap();
        assert!(matches!(
            build_plan(dir.path(), &outside.path().join("fr.json"), "a", "c"),
            Err(WriterError::OutsideRoot(_))
        ));
    }

    #[test]
    fn refuses_parent_traversal() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("project");
        fs::create_dir_all(root.join("locales")).unwrap();
        fs::write(root.join("locales/fr.json"), "{\"a\":\"b\"}\n").unwrap();
        fs::write(parent.path().join("outside.json"), "{\"a\":\"b\"}\n").unwrap();
        assert!(matches!(
            build_plan(&root, Path::new("../outside.json"), "a", "c"),
            Err(WriterError::OutsideRoot(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlink_escapes() {
        let dir = project();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret.json"), "{\"a\":\"b\"}\n").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.json"),
            dir.path().join("locales/link.json"),
        )
        .unwrap();
        assert!(matches!(
            build_plan(dir.path(), Path::new("locales/link.json"), "a", "c"),
            Err(WriterError::OutsideRoot(_))
        ));
    }

    #[test]
    fn refuses_a_backup_outside_the_backup_directory() {
        let dir = project();
        assert!(matches!(
            rollback(dir.path(), "locales/fr.json", Path::new("locales/fr.json")),
            Err(WriterError::InvalidBackup(_))
        ));
    }
}
