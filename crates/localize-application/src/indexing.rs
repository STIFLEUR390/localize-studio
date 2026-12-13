use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use localize_domain::{EntryStatus, IndexReport, IndexSummary, InventoryEntry, ProjectConfig};
use localize_graph::GraphRepository;
use localize_indexer::{inventory, plan_index};
use localize_storage::{Database, IndexRunRecord, ProjectRecord};

use crate::config_store::config_fingerprint;
use crate::error::AppError;
use crate::project::open_project;
use crate::time::now_ms;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunIndexOptions {
    /// Réindexe tout, même les fichiers inchangés.
    pub full: bool,
    /// Sous-chemins relatifs à la racine. Vide = projet complet.
    pub scope: Vec<String>,
}

/// Inventorie, hache, indexe et enregistre le rapport d'exécution.
pub fn run_index(root: &Path, options: RunIndexOptions) -> Result<IndexReport, AppError> {
    let context = open_project(root)?;
    let scope = normalize_scope(&context.root, &options.scope)?;
    let started_at = now_ms();
    let timer = Instant::now();

    let database = Database::open(&ProjectConfig::index_path(&context.root))?;
    let fingerprint = config_fingerprint(&context.config);
    let stored = database.projects().find_by_root(&context.root)?;
    let force = options.full
        || stored
            .as_ref()
            .map(|record| record.config_fingerprint != fingerprint)
            .unwrap_or(true);

    let mut project = context.project.clone();
    if let Some(previous) = &stored {
        project.created_at = previous.project.created_at;
    }
    project.updated_at = now_ms();
    database.projects().upsert(&ProjectRecord {
        project: project.clone(),
        source_locale: context.config.source_locale.to_string(),
        target_locales: context
            .config
            .target_locales
            .iter()
            .map(ToString::to_string)
            .collect(),
        config_fingerprint: fingerprint.clone(),
    })?;

    let report = inventory(&context.root, &context.config)?;
    let previous_files = database.files().list(&project.id)?;
    let plan = plan_index(
        &context.root,
        &report,
        &previous_files,
        &scope,
        now_ms(),
        force,
    )?;
    database
        .files()
        .apply(&project.id, &plan.upserts, &plan.removed)?;

    let all_files = database.files().list(&project.id)?;
    GraphRepository::new(&database).sync_project_files(&project.id, &all_files)?;

    let extraction = crate::extraction::analyze_project(&context, &report)?;
    database
        .extraction_runs()
        .insert(&project.id, &extraction)?;

    let ignored: Vec<InventoryEntry> = report
        .entries
        .iter()
        .filter(|entry| entry.status == EntryStatus::Ignored && in_scope(&entry.path, &scope))
        .cloned()
        .collect();
    let files_seen = report
        .included()
        .filter(|entry| in_scope(&entry.path, &scope))
        .count() as u64;
    let files_forced = report
        .included()
        .filter(|entry| entry.status == EntryStatus::ForcedInclude && in_scope(&entry.path, &scope))
        .count() as u64;
    let summary = IndexSummary {
        files_seen,
        files_indexed: plan.changed_count() as u64,
        files_unchanged: plan.unchanged as u64,
        files_removed: plan.removed.len() as u64,
        files_ignored: ignored.len() as u64,
        files_forced,
    };
    let finished_at = now_ms();
    let duration_ms = timer.elapsed().as_millis() as u64;
    database.index_runs().insert(&IndexRunRecord {
        id: 0,
        project_id: project.id.clone(),
        started_at,
        finished_at,
        duration_ms,
        full: force,
        scope: scope.clone(),
        summary: summary.clone(),
        config_fingerprint: fingerprint,
    })?;

    Ok(IndexReport {
        project_id: project.id.to_string(),
        started_at,
        finished_at,
        duration_ms,
        full: force,
        scope,
        summary,
        ignored,
    })
}

fn normalize_scope(root: &Path, paths: &[String]) -> Result<Vec<String>, AppError> {
    let mut scope = BTreeSet::new();
    for raw in paths {
        let trimmed = raw.trim().trim_start_matches("./").trim_end_matches('/');
        let invalid = trimmed.is_empty()
            || Path::new(trimmed).is_absolute()
            || trimmed.split('/').any(|part| part == "..");
        if invalid {
            return Err(AppError::InvalidScope(raw.clone()));
        }
        if !root.join(trimmed).exists() {
            return Err(AppError::InvalidScope(format!("{raw} (introuvable)")));
        }
        scope.insert(trimmed.replace('\\', "/"));
    }
    Ok(scope.into_iter().collect())
}

fn in_scope(path: &str, scope: &[String]) -> bool {
    scope.is_empty()
        || scope
            .iter()
            .any(|prefix| path == prefix || path.starts_with(&format!("{prefix}/")))
}

/// Explique le statut d'un chemin avec les règles du projet ouvert.
pub fn explain_ignore(root: &Path, target: &Path) -> Result<InventoryEntry, AppError> {
    let context = open_project(root)?;
    Ok(localize_indexer::explain_path(
        &context.root,
        &context.config,
        target,
    )?)
}

/// Compteurs et dernière exécution, sans réindexer.
pub fn project_status(root: &Path) -> Result<StatusView, AppError> {
    let context = open_project(root)?;
    let database = Database::open(&ProjectConfig::index_path(&context.root))?;
    let stored = database.projects().find_by_root(&context.root)?;
    let project = stored
        .as_ref()
        .map(|record| record.project.clone())
        .unwrap_or_else(|| context.project.clone());
    let graph = GraphRepository::new(&database);
    Ok(StatusView {
        project: project.clone(),
        source_locale: context.config.source_locale.clone(),
        target_locales: context.config.target_locales.clone(),
        file_count: database.files().count(&project.id)?,
        graph_nodes: graph.count_nodes(&project.id)?,
        graph_edges: graph.count_edges(&project.id)?,
        last_run: database.index_runs().last(&project.id)?,
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct StatusView {
    pub project: localize_domain::Project,
    pub source_locale: localize_domain::Locale,
    pub target_locales: Vec<localize_domain::Locale>,
    pub file_count: u64,
    pub graph_nodes: u64,
    pub graph_edges: u64,
    pub last_run: Option<IndexRunRecord>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, update_config, ConfigPatch, InitOptions};
    use std::fs;

    fn write(root: &Path, rel: &str, contents: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(dir.path(), ".gitignore", "*.log\n");
        write(dir.path(), "src/a.ts", "export const a = 1;\n");
        write(dir.path(), "README.md", "# démo\n");
        write(dir.path(), "debug.log", "bruit\n");
        dir
    }

    #[test]
    fn indexes_then_reuses_unchanged_files() {
        let dir = project();
        let first = run_index(dir.path(), RunIndexOptions::default()).unwrap();
        assert!(first.full);
        assert_eq!(first.summary.files_indexed, first.summary.files_seen);
        assert!(first.summary.files_indexed >= 3);
        assert!(!first.full || first.summary.files_ignored >= 1);
        assert!(first.ignored.iter().any(|entry| entry.path == "debug.log"));

        let second = run_index(dir.path(), RunIndexOptions::default()).unwrap();
        assert!(!second.full);
        assert_eq!(second.summary.files_indexed, 0);
        assert_eq!(second.summary.files_unchanged, first.summary.files_seen);
    }

    #[test]
    fn detects_changes_and_deletions() {
        let dir = project();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();

        write(dir.path(), "src/a.ts", "export const a = 2;\n");
        let changed = run_index(dir.path(), RunIndexOptions::default()).unwrap();
        assert_eq!(changed.summary.files_indexed, 1);

        fs::remove_file(dir.path().join("README.md")).unwrap();
        let deleted = run_index(dir.path(), RunIndexOptions::default()).unwrap();
        assert_eq!(deleted.summary.files_removed, 1);
    }

    #[test]
    fn config_change_invalidates_the_index() {
        let dir = project();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();

        let patch = ConfigPatch {
            max_file_size: Some(2_000_000),
            ..ConfigPatch::default()
        };
        update_config(dir.path(), patch).unwrap();
        let forced = run_index(dir.path(), RunIndexOptions::default()).unwrap();
        assert!(forced.full);
        assert_eq!(forced.summary.files_indexed, forced.summary.files_seen);
    }

    #[test]
    fn scope_limits_what_is_indexed() {
        let dir = project();
        let scoped = run_index(
            dir.path(),
            RunIndexOptions {
                full: true,
                scope: vec!["src".into()],
            },
        )
        .unwrap();
        assert_eq!(scoped.summary.files_seen, 1);
        assert_eq!(scoped.scope, vec!["src".to_string()]);
    }

    #[test]
    fn status_and_explain_reuse_the_index() {
        let dir = project();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();

        let status = project_status(dir.path()).unwrap();
        assert!(status.file_count >= 3);
        assert_eq!(status.graph_nodes, status.file_count + 1);
        assert!(status.last_run.is_some());

        let entry = explain_ignore(dir.path(), Path::new("debug.log")).unwrap();
        assert_eq!(entry.status, EntryStatus::Ignored);
        assert!(matches!(
            entry.reason,
            Some(localize_domain::ExclusionReason::GitIgnore { .. })
        ));
    }

    #[test]
    fn invalid_scope_is_rejected() {
        let dir = project();
        assert!(matches!(
            run_index(
                dir.path(),
                RunIndexOptions {
                    full: false,
                    scope: vec!["../outside".into()],
                },
            ),
            Err(AppError::InvalidScope(_))
        ));
    }
}
