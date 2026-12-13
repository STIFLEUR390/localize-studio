use rusqlite::{params, Connection, OptionalExtension};

use localize_domain::{ProjectId, TranslationJob};

use crate::error::StorageError;

/// Jobs de traduction persistés en JSON pour permettre la reprise.
pub struct JobRepository<'a> {
    conn: &'a Connection,
}

impl<'a> JobRepository<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn save(&self, project_id: &ProjectId, job: &TranslationJob) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO translation_jobs (id, project_id, created_at, updated_at, payload)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                updated_at = excluded.updated_at,
                payload = excluded.payload",
            params![
                job.id,
                project_id.as_str(),
                job.created_at,
                job.updated_at,
                serde_json::to_string(job)?,
            ],
        )?;
        Ok(())
    }

    pub fn get(
        &self,
        project_id: &ProjectId,
        id: &str,
    ) -> Result<Option<TranslationJob>, StorageError> {
        let payload: Option<String> = self
            .conn
            .query_row(
                "SELECT payload FROM translation_jobs WHERE project_id = ?1 AND id = ?2",
                params![project_id.as_str(), id],
                |row| row.get(0),
            )
            .optional()?;
        payload
            .map(|json| serde_json::from_str(&json).map_err(StorageError::from))
            .transpose()
    }

    pub fn list(&self, project_id: &ProjectId) -> Result<Vec<TranslationJob>, StorageError> {
        let mut statement = self.conn.prepare(
            "SELECT payload FROM translation_jobs
             WHERE project_id = ?1 ORDER BY updated_at DESC",
        )?;
        let rows = statement.query_map(params![project_id.as_str()], |row| {
            let payload: String = row.get(0)?;
            Ok(payload)
        })?;
        let mut jobs = Vec::new();
        for row in rows {
            let payload = row?;
            jobs.push(serde_json::from_str(&payload)?);
        }
        Ok(jobs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use crate::projects::{ProjectRecord, ProjectRepository};
    use localize_domain::{JobItem, JobItemStatus, JobStatus, Locale, Project};

    fn setup() -> (Database, ProjectId) {
        let db = Database::open_in_memory().unwrap();
        let id = ProjectId::parse("p_1").unwrap();
        ProjectRepository::new(db.connection())
            .upsert(&ProjectRecord {
                project: Project {
                    id: id.clone(),
                    root_path: "/tmp/p".into(),
                    config_version: 1,
                    created_at: 1,
                    updated_at: 1,
                },
                source_locale: "en".into(),
                target_locales: vec!["fr".into()],
                config_fingerprint: "fp".into(),
            })
            .unwrap();
        (db, id)
    }

    fn job(id: &str) -> TranslationJob {
        TranslationJob {
            id: id.into(),
            provider_id: "fake".into(),
            target_locale: Locale::parse("fr").unwrap(),
            status: JobStatus::Pending,
            created_at: 1,
            updated_at: 2,
            items: vec![JobItem {
                key: "home.title".into(),
                source_text: "Home".into(),
                status: JobItemStatus::Pending,
                suggestion: None,
                provider: None,
                issues: Vec::new(),
                error: None,
            }],
        }
    }

    #[test]
    fn saves_updates_and_lists_jobs() {
        let (db, id) = setup();
        let jobs = db.jobs();
        jobs.save(&id, &job("job_1")).unwrap();

        let mut updated = job("job_1");
        updated.status = JobStatus::Completed;
        updated.updated_at = 10;
        jobs.save(&id, &updated).unwrap();

        let loaded = jobs.get(&id, "job_1").unwrap().unwrap();
        assert_eq!(loaded.status, JobStatus::Completed);
        assert_eq!(loaded.total(), 1);
        assert_eq!(jobs.list(&id).unwrap().len(), 1);
    }
}
