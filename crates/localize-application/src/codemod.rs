use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use localize_domain::{ExtractionReport, Locale};
use localize_resources::{hash_bytes, ResourceDocument};
use localize_writer::{resolve_project_path, unified_diff, WriterError};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::project::open_project;
use crate::time::now_ms;

pub const CODEMOD_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodemodFileEdit {
    pub file: String,
    pub precondition_hash: String,
    pub new_content: String,
    pub diff: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodemodPlan {
    pub schema_version: u32,
    pub created_at: i64,
    pub key: String,
    pub source_text: String,
    pub target_value: String,
    pub edits: Vec<CodemodFileEdit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodemodApplied {
    pub backups: Vec<String>,
}

/// Remplace un nœud texte Vue par `{{ $t('key') }}` et prépare les ressources.
pub fn preview_codemod(
    root: &Path,
    file: &str,
    text: &str,
    key: &str,
    target_value: &str,
) -> Result<CodemodPlan, AppError> {
    if key.trim().is_empty() || key.chars().any(|character| character.is_whitespace() || matches!(character, '\'' | '"')) {
        return Err(AppError::Domain(localize_domain::DomainError::InvalidConfig(
            "clé invalide : pas d'espace ni de guillemets".into(),
        )));
    }
    if !file.ends_with(".vue") {
        return Err(AppError::Domain(localize_domain::DomainError::InvalidConfig(
            "le codemod phase 1 ne remplace que les nœuds texte des fichiers .vue".into(),
        )));
    }
    let context = open_project(root)?;
    let source_path = resolve_project_path(&context.root, Path::new(file))?;
    let source = fs::read_to_string(&source_path).map_err(|source| AppError::Io {
        path: source_path.clone(),
        source,
    })?;
    let (start, end) = find_text_node(&source, text).ok_or_else(|| {
        AppError::Domain(localize_domain::DomainError::InvalidConfig(format!(
            "texte introuvable comme nœud de template dans {file} : {text}"
        )))
    })?;
    let call = format!("{{{{ $t('{key}') }}}}");
    let mut new_source = String::with_capacity(source.len() + call.len());
    new_source.push_str(&source[..start]);
    new_source.push_str(&call);
    new_source.push_str(&source[end..]);

    let report = crate::extraction::scan_report(&context.root)?;
    let target_locale = context
        .config
        .target_locales
        .first()
        .cloned()
        .ok_or_else(|| {
            AppError::Domain(localize_domain::DomainError::InvalidConfig(
                "aucune locale cible configurée".into(),
            ))
        })?;
    let source_file = resource_file_for(&report, &context.config.source_locale)
        .ok_or_else(|| missing_resources(&context.config.source_locale))?;
    let target_file =
        resource_file_for(&report, &target_locale).ok_or_else(|| missing_resources(&target_locale))?;

    let mut edits = Vec::new();
    push_edit(&context.root, file, &new_source, &mut edits)?;
    push_resource_edit(&context.root, &source_file, key, text, &mut edits)?;
    push_resource_edit(&context.root, &target_file, key, target_value, &mut edits)?;

    Ok(CodemodPlan {
        schema_version: CODEMOD_SCHEMA_VERSION,
        created_at: now_ms(),
        key: key.to_string(),
        source_text: text.to_string(),
        target_value: target_value.to_string(),
        edits,
    })
}

fn missing_resources(locale: &Locale) -> AppError {
    AppError::Domain(localize_domain::DomainError::InvalidConfig(format!(
        "aucun fichier de ressources pour {locale} : créez locales/{locale}.json (avec au moins une clé), puis réindexez"
    )))
}

fn resource_file_for(report: &ExtractionReport, locale: &Locale) -> Option<String> {
    let mut files: BTreeMap<&str, usize> = BTreeMap::new();
    for resource in report
        .resources
        .iter()
        .filter(|resource| &resource.locale == locale)
    {
        *files.entry(resource.file.as_str()).or_default() += 1;
    }
    files
        .into_iter()
        .max_by(|left, right| left.1.cmp(&right.1).then_with(|| right.0.cmp(left.0)))
        .map(|(file, _)| file.to_string())
}

fn push_resource_edit(
    root: &Path,
    file: &str,
    key: &str,
    value: &str,
    edits: &mut Vec<CodemodFileEdit>,
) -> Result<(), AppError> {
    let path = resolve_project_path(root, Path::new(file))?;
    let (mut document, _hash) = ResourceDocument::from_file(&path)?;
    document.set(key, value)?;
    push_edit(root, file, &document.to_json(), edits)
}

fn push_edit(
    root: &Path,
    file: &str,
    new_content: &str,
    edits: &mut Vec<CodemodFileEdit>,
) -> Result<(), AppError> {
    let path = resolve_project_path(root, Path::new(file))?;
    let bytes = fs::read(&path).map_err(|source| AppError::Io {
        path: path.clone(),
        source,
    })?;
    if bytes == new_content.as_bytes() {
        return Ok(());
    }
    edits.push(CodemodFileEdit {
        file: file.to_string(),
        precondition_hash: hash_bytes(&bytes),
        diff: unified_diff(file, &String::from_utf8_lossy(&bytes), new_content),
        new_content: new_content.to_string(),
    });
    Ok(())
}

/// Localise le nœud texte exact entre `>` et `<`, hors moustaches et hors script.
fn find_text_node(source: &str, text: &str) -> Option<(usize, usize)> {
    let mut offset = 0;
    while let Some(relative) = source[offset..].find(text) {
        let start = offset + relative;
        let end = start + text.len();
        let before = &source[..start];
        let after = &source[end..];
        let previous = before.chars().rev().find(|character| !character.is_whitespace());
        let next = after.chars().find(|character| !character.is_whitespace());
        let in_template = before
            .rfind("<template")
            .is_none_or(|open| before.rfind("</template>").is_none_or(|close| open > close));
        let in_mustache = before
            .rfind("{{")
            .is_some_and(|open| before.rfind("}}").is_none_or(|close| open > close));
        if previous == Some('>') && next == Some('<') && in_template && !in_mustache {
            return Some((start, end));
        }
        offset = start + 1;
    }
    None
}

/// Applique un plan seulement si tous les hashes correspondent encore.
pub fn apply_codemod(root: &Path, plan: &CodemodPlan) -> Result<CodemodApplied, AppError> {
    if plan.schema_version != CODEMOD_SCHEMA_VERSION {
        return Err(AppError::Domain(localize_domain::DomainError::InvalidConfig(
            format!(
                "plan codemod version {} non supporté",
                plan.schema_version
            ),
        )));
    }
    let context = open_project(root)?;
    let backups_dir = context.root.join(".localize/backups");
    fs::create_dir_all(&backups_dir).map_err(|source| AppError::Io {
        path: backups_dir.clone(),
        source,
    })?;

    let mut written: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut backups = Vec::new();
    for (index, edit) in plan.edits.iter().enumerate() {
        let target = resolve_project_path(&context.root, Path::new(&edit.file))?;
        let current = fs::read(&target).map_err(|source| AppError::Io {
            path: target.clone(),
            source,
        })?;
        let actual = hash_bytes(&current);
        if actual != edit.precondition_hash {
            restore(&written);
            return Err(AppError::Writer(WriterError::StaleFile {
                path: target,
                expected: edit.precondition_hash.clone(),
                actual,
            }));
        }
        let name = format!(
            "{}-{}-{}",
            now_ms(),
            index,
            edit.file.replace(['/', '\\'], "_")
        );
        let backup = backups_dir.join(name);
        fs::write(&backup, &current).map_err(|source| AppError::Io {
            path: backup.clone(),
            source,
        })?;
        if let Err(error) = localize_resources::write_atomic_bytes(
            &target,
            edit.new_content.as_bytes(),
            Some(&edit.precondition_hash),
        ) {
            restore(&written);
            return Err(AppError::Resource(error));
        }
        written.push((target, backup.clone()));
        backups.push(
            backup
                .strip_prefix(&context.root)
                .unwrap_or(&backup)
                .to_string_lossy()
                .replace('\\', "/"),
        );
    }
    Ok(CodemodApplied { backups })
}

fn restore(written: &[(PathBuf, PathBuf)]) {
    for (target, backup) in written.iter().rev() {
        if let Ok(bytes) = fs::read(backup) {
            let _ = localize_resources::write_atomic_bytes(target, &bytes, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indexing::{run_index, RunIndexOptions};
    use crate::project::{init_project, InitOptions};
    use localize_domain::Locale as LocalizeLocale;
    use std::fs;

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        init_project(
            dir.path(),
            InitOptions {
                source_locale: LocalizeLocale::parse("fr").unwrap(),
                target_locales: vec![LocalizeLocale::parse("en").unwrap()],
                force: false,
            },
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("locales")).unwrap();
        fs::create_dir_all(dir.path().join("app")).unwrap();
        fs::write(
            dir.path().join("locales/fr.json"),
            r#"{"common":{"aide":"Aide"}}"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("locales/en.json"),
            r#"{"common":{"aide":"Help"}}"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("app/aide.vue"),
            "<template>\n  <h1>Aide</h1>\n</template>\n",
        )
        .unwrap();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        dir
    }

    #[test]
    fn previews_and_applies_a_template_replacement() {
        let dir = project();
        let plan = preview_codemod(
            dir.path(),
            "app/aide.vue",
            "Aide",
            "common.nouveau",
            "New",
        )
        .unwrap();
        assert_eq!(plan.edits.len(), 3);
        assert!(plan
            .edits
            .iter()
            .any(|edit| edit.new_content.contains("{{ $t('common.nouveau') }}")));
        assert!(fs::read_to_string(dir.path().join("app/aide.vue"))
            .unwrap()
            .contains("<h1>Aide</h1>"));

        let result = apply_codemod(dir.path(), &plan).unwrap();
        assert_eq!(result.backups.len(), 3);
        assert!(fs::read_to_string(dir.path().join("app/aide.vue"))
            .unwrap()
            .contains("{{ $t('common.nouveau') }}"));
        let fr: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.path().join("locales/fr.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(fr["common"]["nouveau"], "Aide");
        let en: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.path().join("locales/en.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(en["common"]["nouveau"], "New");
    }

    #[test]
    fn refuses_a_stale_plan() {
        let dir = project();
        let plan = preview_codemod(
            dir.path(),
            "app/aide.vue",
            "Aide",
            "common.aide",
            "Help",
        )
        .unwrap();
        fs::write(
            dir.path().join("app/aide.vue"),
            "<template><h1>Aide modifiée</h1></template>",
        )
        .unwrap();
        assert!(matches!(
            apply_codemod(dir.path(), &plan),
            Err(AppError::Writer(WriterError::StaleFile { .. }))
        ));
    }

    #[test]
    fn explains_how_to_create_missing_resources() {
        let dir = project();
        fs::write(dir.path().join("locales/en.json"), "{}").unwrap();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let error = preview_codemod(
            dir.path(),
            "app/aide.vue",
            "Aide",
            "common.nouveau",
            "New",
        )
        .unwrap_err();
        assert!(error.to_string().contains("locales/en.json"));
    }

    #[test]
    fn refuses_text_outside_a_template_node() {
        let dir = project();
        let error = preview_codemod(
            dir.path(),
            "app/aide.vue",
            "common",
            "common.aide",
            "Help",
        );
        assert!(error.is_err());
    }
}
