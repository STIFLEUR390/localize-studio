use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use localize_domain::{IndexSummary, ProjectId};

use crate::error::StorageError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexRunRecord {
    pub id: i64,
    pub project_id: ProjectId,
    pub started_at: i64,
    pub finished_at: i64,
    pub duration_ms: u64,
    pub full: bool,
    pub scope: Vec<String>,
    pub summary: IndexSummary,
    pub config_fingerprint: String,
}

pub struct IndexRunRepository<'a> {
    conn: &'a Connection,
}

impl<'a> IndexRunRepository<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn insert(&self, run: &IndexRunRecord) -> Result<i64, StorageError> {
        self.conn.execute(
            "INSERT INTO index_runs (
                project_id, started_at, finished_at, duration_ms, full, scope,
                files_seen, files_indexed, files_unchanged, files_removed,
                files_ignored, files_forced, config_fingerprint
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                run.project_id.as_str(),
                run.started_at,
                run.finished_at,
                run.duration_ms,
                run.full,
                serde_json::to_string(&run.scope)?,
                run.summary.files_seen,
                run.summary.files_indexed,
                run.summary.files_unchanged,
                run.summary.files_removed,
                run.summary.files_ignored,
                run.summary.files_forced,
                run.config_fingerprint,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn last(&self, project_id: &ProjectId) -> Result<Option<IndexRunRecord>, StorageError> {
        self.conn
            .query_row(
                "SELECT id, started_at, finished_at, duration_ms, full, scope,
                        files_seen, files_indexed, files_unchanged, files_removed,
                        files_ignored, files_forced, config_fingerprint
                 FROM index_runs WHERE project_id = ?1 ORDER BY id DESC LIMIT 1",
                params![project_id.as_str()],
                |row| {
                    let scope: String = row.get(5)?;
                    Ok(IndexRunRecord {
                        id: row.get(0)?,
                        project_id: project_id.clone(),
                        started_at: row.get(1)?,
                        finished_at: row.get(2)?,
                        duration_ms: row.get(3)?,
                        full: row.get(4)?,
                        scope: serde_json::from_str(&scope).unwrap_or_default(),
                        summary: IndexSummary {
                            files_seen: row.get(6)?,
                            files_indexed: row.get(7)?,
                            files_unchanged: row.get(8)?,
                            files_removed: row.get(9)?,
                            files_ignored: row.get(10)?,
                            files_forced: row.get(11)?,
                        },
                        config_fingerprint: row.get(12)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use crate::projects::{ProjectRecord, ProjectRepository};
    use localize_domain::Project;

    fn setup() -> (Database, ProjectId) {
        let db = Database::open_in_memory().unwrap();
        let project_id = ProjectId::parse("p_1").unwrap();
        ProjectRepository::new(db.connection())
            .upsert(&ProjectRecord {
                project: Project {
                    id: project_id.clone(),
                    root_path: "/tmp/project".into(),
                    config_version: 1,
                    created_at: 1,
                    updated_at: 1,
                },
                source_locale: "en".into(),
                target_locales: vec!["fr".into()],
                config_fingerprint: "fp".into(),
            })
            .unwrap();
        (db, project_id)
    }

    fn run(project_id: &ProjectId, indexed: u64) -> IndexRunRecord {
        IndexRunRecord {
            id: 0,
            project_id: project_id.clone(),
            started_at: 100,
            finished_at: 200,
            duration_ms: 100,
            full: true,
            scope: vec!["src".into()],
            summary: IndexSummary {
                files_seen: 4,
                files_indexed: indexed,
                ..IndexSummary::default()
            },
            config_fingerprint: "fp".into(),
        }
    }

    #[test]
    fn records_and_reads_the_last_run() {
        let (db, id) = setup();
        let runs = db.index_runs();
        assert!(runs.last(&id).unwrap().is_none());

        let first = runs.insert(&run(&id, 2)).unwrap();
        let second = runs.insert(&run(&id, 3)).unwrap();
        assert!(second > first);

        let stored = runs.last(&id).unwrap().unwrap();
        assert_eq!(stored.id, second);
        assert_eq!(stored.summary.files_indexed, 3);
        assert_eq!(stored.scope, vec!["src".to_string()]);
        assert!(stored.full);
    }
}
