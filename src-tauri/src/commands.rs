use std::path::Path;

use localize_application::{
    add_glossary_term, apply_change, delete_provider, glossary, init_project,
    load_project_profile, open_project, preview_change, project_status, providers,
    refresh_project_profile, remove_glossary_term, rollback_change, run_index,
    save_project_profile, save_provider, scan_report, suggest_destination, test_provider,
    translate_batch, translate_string, translation_prompt, update_config, validate_project,
    AppError, ConfigPatch, InitOptions, RunIndexOptions, StatusView,
};
use localize_domain::{
    BatchResult, DestinationSuggestion, ExtractionReport, GlossaryTerm, IndexReport, Issue, Locale,
    ProjectConfig, ProjectProfile, PromptPreview, ProviderConfig, ProviderTest,
    TranslationSuggestion,
};
use localize_writer::{ApplyResult, ChangePlan};
use serde::Deserialize;

type CmdResult<T> = Result<T, String>;

/// Les cas d'usage sont synchrones : les exécuter hors du thread UI.
async fn blocking<T, F>(task: F) -> CmdResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn localize_status(root: String) -> CmdResult<StatusView> {
    blocking(move || project_status(Path::new(&root))).await
}

#[tauri::command]
pub async fn localize_config(root: String) -> CmdResult<ProjectConfig> {
    blocking(move || Ok(open_project(Path::new(&root))?.config)).await
}

#[tauri::command]
pub async fn localize_init(
    root: String,
    source: String,
    targets: Vec<String>,
    force: bool,
) -> CmdResult<StatusView> {
    blocking(move || {
        let source_locale = source.parse::<Locale>()?;
        let target_locales = targets
            .into_iter()
            .map(|value| value.parse::<Locale>().map_err(AppError::from))
            .collect::<Result<Vec<_>, _>>()?;
        init_project(
            Path::new(&root),
            InitOptions {
                source_locale,
                target_locales,
                force,
            },
        )?;
        project_status(Path::new(&root))
    })
    .await
}

#[derive(Debug, Deserialize)]
pub struct ConfigPatchArgs {
    pub source_locale: Option<String>,
    pub target_locales: Option<Vec<String>>,
    pub forced_includes: Option<Vec<String>>,
    pub excludes: Option<Vec<String>>,
    pub max_file_size: Option<u64>,
}

impl ConfigPatchArgs {
    fn into_patch(self) -> Result<ConfigPatch, AppError> {
        let locales = |values: Vec<String>| {
            values
                .into_iter()
                .map(|value| value.parse::<Locale>().map_err(AppError::from))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(ConfigPatch {
            source_locale: self
                .source_locale
                .map(|value| value.parse::<Locale>().map_err(AppError::from))
                .transpose()?,
            target_locales: self.target_locales.map(locales).transpose()?,
            forced_includes: self.forced_includes,
            excludes: self.excludes,
            max_file_size: self.max_file_size,
        })
    }
}

#[tauri::command]
pub async fn localize_update_config(
    root: String,
    patch: ConfigPatchArgs,
) -> CmdResult<ProjectConfig> {
    blocking(move || {
        let patch = patch.into_patch()?;
        Ok(update_config(Path::new(&root), patch)?.config)
    })
    .await
}

#[tauri::command]
pub async fn localize_index(root: String, full: bool) -> CmdResult<IndexReport> {
    blocking(move || {
        run_index(
            Path::new(&root),
            RunIndexOptions {
                full,
                scope: Vec::new(),
            },
        )
    })
    .await
}

#[tauri::command]
pub async fn localize_scan(root: String) -> CmdResult<Option<ExtractionReport>> {
    blocking(move || match scan_report(Path::new(&root)) {
        Ok(report) => Ok(Some(report)),
        Err(AppError::NoExtraction) => Ok(None),
        Err(error) => Err(error),
    })
    .await
}

#[tauri::command]
pub async fn localize_validate(root: String) -> CmdResult<Vec<Issue>> {
    blocking(move || validate_project(Path::new(&root))).await
}

#[tauri::command]
pub async fn localize_preview(
    root: String,
    file: String,
    key: String,
    value: String,
) -> CmdResult<ChangePlan> {
    blocking(move || preview_change(Path::new(&root), Path::new(&file), &key, &value)).await
}

#[tauri::command]
pub async fn localize_apply(
    root: String,
    file: String,
    key: String,
    value: String,
    hash: String,
) -> CmdResult<ApplyResult> {
    blocking(move || {
        apply_change(
            Path::new(&root),
            Path::new(&file),
            &key,
            &value,
            &hash,
        )
    })
    .await
}

#[tauri::command]
pub async fn localize_rollback(
    root: String,
    backup: String,
    file: String,
) -> CmdResult<()> {
    blocking(move || rollback_change(Path::new(&root), &backup, Path::new(&file))).await
}

#[tauri::command]
pub async fn localize_profile(root: String) -> CmdResult<ProjectProfile> {
    blocking(move || load_project_profile(Path::new(&root))).await
}

#[tauri::command]
pub async fn localize_profile_refresh(root: String) -> CmdResult<ProjectProfile> {
    blocking(move || refresh_project_profile(Path::new(&root))).await
}

#[tauri::command]
pub async fn localize_profile_save(
    root: String,
    profile: ProjectProfile,
) -> CmdResult<ProjectProfile> {
    blocking(move || save_project_profile(Path::new(&root), profile)).await
}

#[tauri::command]
pub async fn localize_glossary(root: String) -> CmdResult<Vec<GlossaryTerm>> {
    blocking(move || glossary(Path::new(&root))).await
}

#[tauri::command]
pub async fn localize_glossary_add(
    root: String,
    term: GlossaryTerm,
) -> CmdResult<Vec<GlossaryTerm>> {
    blocking(move || add_glossary_term(Path::new(&root), term)).await
}

#[tauri::command]
pub async fn localize_glossary_remove(
    root: String,
    term: String,
    locale: String,
) -> CmdResult<Vec<GlossaryTerm>> {
    blocking(move || {
        let locale = locale.parse::<Locale>()?;
        remove_glossary_term(Path::new(&root), &term, &locale)
    })
    .await
}

#[tauri::command]
pub async fn localize_providers(root: String) -> CmdResult<Vec<ProviderConfig>> {
    blocking(move || providers(Path::new(&root))).await
}

#[tauri::command]
pub async fn localize_provider_save(
    root: String,
    provider: ProviderConfig,
) -> CmdResult<Vec<ProviderConfig>> {
    blocking(move || save_provider(Path::new(&root), provider)).await
}

#[tauri::command]
pub async fn localize_provider_delete(
    root: String,
    id: String,
) -> CmdResult<Vec<ProviderConfig>> {
    blocking(move || delete_provider(Path::new(&root), &id)).await
}

#[tauri::command]
pub async fn localize_provider_test(root: String, id: String) -> CmdResult<ProviderTest> {
    blocking(move || test_provider(Path::new(&root), &id)).await
}

#[tauri::command]
pub async fn localize_translation_prompt(
    root: String,
    target: String,
    key: String,
    text: String,
    context: String,
) -> CmdResult<PromptPreview> {
    blocking(move || {
        let target = target.parse::<Locale>()?;
        translation_prompt(Path::new(&root), target, key, text, context)
    })
    .await
}

#[tauri::command]
pub async fn localize_translate(
    root: String,
    provider: String,
    target: String,
    key: String,
    text: String,
    context: String,
) -> CmdResult<TranslationSuggestion> {
    blocking(move || {
        let target = target.parse::<Locale>()?;
        translate_string(Path::new(&root), &provider, target, key, text, context)
    })
    .await
}

#[tauri::command]
pub async fn localize_translate_batch(
    root: String,
    provider: String,
    target: String,
    limit: Option<usize>,
) -> CmdResult<BatchResult> {
    blocking(move || {
        let target = target.parse::<Locale>()?;
        translate_batch(Path::new(&root), &provider, target, limit)
    })
    .await
}

#[tauri::command]
pub async fn localize_destination(
    root: String,
    target: String,
    text: String,
    key: Option<String>,
) -> CmdResult<DestinationSuggestion> {
    blocking(move || {
        let target = target.parse::<Locale>()?;
        suggest_destination(Path::new(&root), target, text, key)
    })
    .await
}
