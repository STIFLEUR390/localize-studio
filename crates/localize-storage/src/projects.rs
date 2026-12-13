use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use localize_domain::{Project, ProjectId};

use crate::error::StorageError;

/// Projet persistant, avec le miroir de sa configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRecord {
    pub project: Project,
    pub source_locale: String,
    pub target_locales: Vec<String>,
    pub config_fingerprint: String,
}

pub struct ProjectRepository<'a> {
    conn: &'a Connection,
}

impl<'a> ProjectRepository<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn upsert(&self, record: &ProjectRecord) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO projects (
                id, root_path, source_locale, target_locales, config_version,
                config_fingerprint, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                root_path = excluded.root_path,
                source_locale = excluded.source_locale,
                target_locales = excluded.target_locales,
                config_version = excluded.config_version,
                config_fingerprint = excluded.config_fingerprint,
                updated_at = excluded.updated_at",
            params![
                record.project.id.as_str(),
                record.project.root_path.to_string_lossy(),
                record.source_locale,
                serde_json::to_string(&record.target_locales)?,
                record.project.config_version,
                record.config_fingerprint,
                record.project.created_at,
                record.project.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn find_by_root(&self, root: &Path) -> Result<Option<ProjectRecord>, StorageError> {
        let root = root.to_string_lossy().into_owned();
        self.conn
            .query_row(
                "SELECT id, root_path, source_locale, target_locales, config_version,
                        config_fingerprint, created_at, updated_at
                 FROM projects WHERE root_path = ?1",
                params![root],
                map_record,
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn get(&self, id: &ProjectId) -> Result<Option<ProjectRecord>, StorageError> {
        self.conn
            .query_row(
                "SELECT id, root_path, source_locale, target_locales, config_version,
                        config_fingerprint, created_at, updated_at
                 FROM projects WHERE id = ?1",
                params![id.as_str()],
                map_record,
            )
            .optional()
            .map_err(StorageError::from)
    }
}

fn map_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectRecord> {
    use rusqlite::types::Type;
    let id: String = row.get(0)?;
    let target_locales: String = row.get(3)?;
    Ok(ProjectRecord {
        project: Project {
            id: ProjectId::parse(id.clone()).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    Type::Text,
                    Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        error.to_string(),
                    )),
                )
            })?,
            root_path: row.get::<_, String>(1)?.into(),
            config_version: row.get(4)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        },
        source_locale: row.get(2)?,
        target_locales: serde_json::from_str(&target_locales).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(3, Type::Text, Box::new(error))
        })?,
        config_fingerprint: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    fn record(id: &str, root: &Path) -> ProjectRecord {
        ProjectRecord {
            project: Project {
                id: ProjectId::parse(id).unwrap(),
                root_path: root.to_path_buf(),
                config_version: 1,
                created_at: 10,
                updated_at: 20,
            },
            source_locale: "en".into(),
            target_locales: vec!["fr".into(), "de".into()],
            config_fingerprint: "abc".into(),
        }
    }

    #[test]
    fn upserts_and_reads_by_root() {
        let db = Database::open_in_memory().unwrap();
        let projects = db.projects();
        let dir = tempfile::tempdir().unwrap();
        let value = record("p_1", dir.path());

        projects.upsert(&value).unwrap();
        assert_eq!(
            projects.find_by_root(dir.path()).unwrap(),
            Some(value.clone())
        );
        assert_eq!(projects.get(&value.project.id).unwrap(), Some(value));
    }

    #[test]
    fn upsert_updates_metadata() {
        let db = Database::open_in_memory().unwrap();
        let projects = db.projects();
        let dir = tempfile::tempdir().unwrap();
        let mut value = record("p_1", dir.path());
        projects.upsert(&value).unwrap();

        value.config_fingerprint = "def".into();
        value.project.updated_at = 30;
        projects.upsert(&value).unwrap();
        let stored = projects.find_by_root(dir.path()).unwrap().unwrap();
        assert_eq!(stored.config_fingerprint, "def");
        assert_eq!(stored.project.updated_at, 30);
    }
}
