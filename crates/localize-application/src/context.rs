use std::path::Path;

use localize_domain::ProjectProfile;

use crate::error::AppError;
use crate::project::open_project;
use crate::time::now_ms;

pub fn load_project_profile(root: &Path) -> Result<ProjectProfile, AppError> {
    let context = open_project(root)?;
    Ok(localize_context::load_profile(&context.root)?)
}

/// Reconstruit le profil à partir des preuves du dépôt, sans rien confirmer.
pub fn refresh_project_profile(root: &Path) -> Result<ProjectProfile, AppError> {
    let context = open_project(root)?;
    let profile = localize_context::build_profile(&context.root)?;
    localize_context::save_profile(&context.root, &profile)?;
    Ok(profile)
}

/// Enregistre une version éditée par l'utilisateur ; cela vaut confirmation.
pub fn save_project_profile(
    root: &Path,
    mut profile: ProjectProfile,
) -> Result<ProjectProfile, AppError> {
    let context = open_project(root)?;
    profile.confirmed = true;
    profile.updated_at = now_ms();
    localize_context::save_profile(&context.root, &profile)?;
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};
    use std::fs;

    #[test]
    fn refreshes_then_saves_a_confirmed_profile() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        fs::write(
            dir.path().join("README.md"),
            "A localization tool for developers.\n",
        )
        .unwrap();

        let refreshed = refresh_project_profile(dir.path()).unwrap();
        assert!(!refreshed.confirmed);
        assert!(dir.path().join(".localize/profile.json").is_file());

        let mut edited = refreshed;
        edited.summary = "Résumé validé".into();
        let saved = save_project_profile(dir.path(), edited).unwrap();
        assert!(saved.confirmed);
        assert_eq!(
            load_project_profile(dir.path()).unwrap().summary,
            "Résumé validé"
        );
    }
}
