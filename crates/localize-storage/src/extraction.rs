use rusqlite::{params, Connection, OptionalExtension};

use localize_domain::{ExtractionReport, ProjectId};

use crate::error::StorageError;

/// Historique des analyses d'extraction, rapport JSON complet.
pub struct ExtractionRepository<'a> {
    conn: &'a Connection,
}

impl<'a> ExtractionRepository<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn insert(
        &self,
        project_id: &ProjectId,
        report: &ExtractionReport,
    ) -> Result<i64, StorageError> {
        self.conn.execute(
            "INSERT INTO extraction_runs (project_id, generated_at, report)
             VALUES (?1, ?2, ?3)",
            params![
                project_id.as_str(),
                report.generated_at,
                serde_json::to_string(report)?,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn last(&self, project_id: &ProjectId) -> Result<Option<ExtractionReport>, StorageError> {
        let report: Option<String> = self
            .conn
            .query_row(
                "SELECT report FROM extraction_runs
                 WHERE project_id = ?1 ORDER BY id DESC LIMIT 1",
                params![project_id.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        report
            .map(|json| serde_json::from_str(&json).map_err(StorageError::from))
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use crate::projects::{ProjectRecord, ProjectRepository};
    use localize_domain::{CoverageStats, Project};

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

    fn report(title: &str) -> ExtractionReport {
        ExtractionReport {
            generated_at: 42,
            candidates: Vec::new(),
            usages: Vec::new(),
            resources: Vec::new(),
            coverage: CoverageStats {
                files_analyzed: 1,
                ..CoverageStats::default()
            },
            errors: vec![title.to_string()],
        }
    }

    #[test]
    fn keeps_the_last_report() {
        let (db, id) = setup();
        let repo = db.extraction_runs();
        assert!(repo.last(&id).unwrap().is_none());
        repo.insert(&id, &report("first")).unwrap();
        repo.insert(&id, &report("second")).unwrap();
        let stored = repo.last(&id).unwrap().unwrap();
        assert_eq!(stored.errors, vec!["second".to_string()]);
        assert_eq!(stored.coverage.files_analyzed, 1);
    }
}
