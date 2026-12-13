/// Migrations appliquées dans l'ordre, chacune dans sa transaction.
pub(super) const MIGRATIONS: &[(u32, &str)] = &[
    (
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
    ),
    (
        2,
        r#"
CREATE TABLE graph_nodes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    ref_id TEXT NOT NULL,
    label TEXT NOT NULL,
    UNIQUE (project_id, kind, ref_id)
);
CREATE INDEX graph_nodes_project_kind ON graph_nodes(project_id, kind);

CREATE TABLE graph_edges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    source_id INTEGER NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,
    target_id INTEGER NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    UNIQUE (project_id, source_id, target_id, kind)
);
CREATE INDEX graph_edges_source ON graph_edges(project_id, source_id);
CREATE INDEX graph_edges_target ON graph_edges(project_id, target_id);
"#,
    ),
    (
        3,
        r#"
CREATE TABLE extraction_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    generated_at INTEGER NOT NULL,
    report TEXT NOT NULL
);
CREATE INDEX extraction_runs_project ON extraction_runs(project_id, id DESC);
"#,
    ),
    (
        4,
        r#"
CREATE TABLE translation_jobs (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    payload TEXT NOT NULL
);
CREATE INDEX translation_jobs_project ON translation_jobs(project_id, updated_at DESC);
"#,
    ),
];
