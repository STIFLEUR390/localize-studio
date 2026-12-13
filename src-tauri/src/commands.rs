use std::path::Path;

use localize_application::{
    apply_change, init_project, open_project, preview_change, project_status, rollback_change,
    run_index, scan_report, update_config, validate_project, AppError, ConfigPatch, InitOptions,
    RunIndexOptions, StatusView,
};
use localize_domain::{ExtractionReport, IndexReport, Issue, Locale, ProjectConfig};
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
