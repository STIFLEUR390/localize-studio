use std::path::Path;

use localize_domain::{GlossaryTerm, Locale, ProjectProfile};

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

pub fn glossary(root: &Path) -> Result<Vec<GlossaryTerm>, AppError> {
    let context = open_project(root)?;
    Ok(localize_context::load_glossary(&context.root)?)
}

pub fn add_glossary_term(root: &Path, term: GlossaryTerm) -> Result<Vec<GlossaryTerm>, AppError> {
    let context = open_project(root)?;
    let mut terms = localize_context::load_glossary(&context.root)?;
    localize_context::upsert_term(&mut terms, term)?;
    localize_context::save_glossary(&context.root, &terms)?;
    Ok(terms)
}

pub fn remove_glossary_term(
    root: &Path,
    source_term: &str,
    locale: &Locale,
) -> Result<Vec<GlossaryTerm>, AppError> {
    let context = open_project(root)?;
    let mut terms = localize_context::load_glossary(&context.root)?;
    localize_context::remove_term(&mut terms, source_term, locale);
    localize_context::save_glossary(&context.root, &terms)?;
    Ok(terms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};
    use std::fs;

    #[test]
    fn adds_and_removes_glossary_terms() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        let term = GlossaryTerm {
            source_term: "workspace".into(),
            locale: Locale::parse("fr").unwrap(),
            preferred: "espace de travail".into(),
            forbidden: vec!["atelier".into()],
            definition: "Zone de travail".into(),
            notes: String::new(),
        };
        let terms = add_glossary_term(dir.path(), term).unwrap();
        assert_eq!(terms.len(), 1);
        assert_eq!(glossary(dir.path()).unwrap().len(), 1);
        let remaining =
            remove_glossary_term(dir.path(), "Workspace", &Locale::parse("fr").unwrap()).unwrap();
        assert!(remaining.is_empty());
    }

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
