/// Migrations appliquées dans l'ordre, chacune dans sa transaction.
pub(super) const MIGRATIONS: &[(u32, &str)] = &[(
    1,
    r#"
CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    root_path TEXT NOT NULL UNIQUE,
    source_locale TEXT NOT NULL,
    target_locales TEXT NOT NULL,
    config_version INTEGER NOT NULL,
    config_fingerprint TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE files (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    kind TEXT NOT NULL,
    language TEXT NOT NULL,
    size INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    last_indexed_at INTEGER NOT NULL,
    PRIMARY KEY (project_id, path)
);
CREATE INDEX files_project_hash ON files(project_id, content_hash);

CREATE TABLE index_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    started_at INTEGER NOT NULL,
    finished_at INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    full INTEGER NOT NULL,
    scope TEXT NOT NULL,
    files_seen INTEGER NOT NULL,
    files_indexed INTEGER NOT NULL,
    files_unchanged INTEGER NOT NULL,
    files_removed INTEGER NOT NULL,
    files_ignored INTEGER NOT NULL,
    files_forced INTEGER NOT NULL,
    config_fingerprint TEXT NOT NULL
);
CREATE INDEX index_runs_project_finished ON index_runs(project_id, finished_at DESC);
"#,
)];
