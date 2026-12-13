use rusqlite::{params, Connection};

use localize_domain::{FileKind, FileLanguage, FileRecord, ProjectId};

use crate::error::StorageError;

pub struct FileRepository<'a> {
    conn: &'a Connection,
}

impl<'a> FileRepository<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn list(&self, project_id: &ProjectId) -> Result<Vec<FileRecord>, StorageError> {
        let mut statement = self.conn.prepare(
            "SELECT path, kind, language, size, content_hash, last_indexed_at
             FROM files WHERE project_id = ?1 ORDER BY path",
        )?;
        let rows = statement.query_map(params![project_id.as_str()], |row| {
            let kind: String = row.get(1)?;
            let language: String = row.get(2)?;
            Ok(FileRecord {
                path: row.get(0)?,
                kind: serde_json::from_str(&kind).unwrap_or(FileKind::Other),
                language: serde_json::from_str(&language).unwrap_or(FileLanguage::Other),
                size: row.get(3)?,
                content_hash: row.get(4)?,
                last_indexed_at: row.get(5)?,
            })
        })?;
        rows.collect::<Result<_, _>>().map_err(StorageError::from)
    }

    pub fn count(&self, project_id: &ProjectId) -> Result<u64, StorageError> {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM files WHERE project_id = ?1",
                params![project_id.as_str()],
                |row| row.get(0),
            )
            .map_err(StorageError::from)
    }

    /// Applique le plan dans une transaction unique : jamais d'index à moitié écrit.
    pub fn apply(
        &self,
        project_id: &ProjectId,
        upserts: &[FileRecord],
        removed: &[String],
    ) -> Result<(), StorageError> {
        let transaction = self.conn.unchecked_transaction()?;
        {
            let mut statement = transaction.prepare(
                "INSERT INTO files (project_id, path, kind, language, size, content_hash, last_indexed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(project_id, path) DO UPDATE SET
                    kind = excluded.kind,
                    language = excluded.language,
                    size = excluded.size,
                    content_hash = excluded.content_hash,
                    last_indexed_at = excluded.last_indexed_at",
            )?;
            for file in upserts {
                statement.execute(params![
                    project_id.as_str(),
                    file.path,
                    serde_json::to_string(&file.kind)?,
                    serde_json::to_string(&file.language)?,
                    file.size,
                    file.content_hash,
                    file.last_indexed_at,
                ])?;
            }
        }
        {
            let mut statement =
                transaction.prepare("DELETE FROM files WHERE project_id = ?1 AND path = ?2")?;
            for path in removed {
                statement.execute(params![project_id.as_str(), path])?;
            }
        }
        transaction.commit().map_err(StorageError::from)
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

    fn file(path: &str, hash: &str) -> FileRecord {
        FileRecord {
            path: path.into(),
            kind: FileKind::Source,
            language: FileLanguage::TypeScript,
            size: 10,
            content_hash: hash.into(),
            last_indexed_at: 5,
        }
    }

    #[test]
    fn applies_upserts_and_removals() {
        let (db, id) = setup();
        let files = db.files();
        files
            .apply(&id, &[file("src/a.ts", "h1"), file("src/b.ts", "h2")], &[])
            .unwrap();
        assert_eq!(files.count(&id).unwrap(), 2);

        files
            .apply(&id, &[file("src/a.ts", "h1b")], &["src/b.ts".into()])
            .unwrap();
        let stored = files.list(&id).unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].path, "src/a.ts");
        assert_eq!(stored[0].content_hash, "h1b");
    }

    #[test]
    fn deletes_with_project_cascade() {
        let (db, id) = setup();
        db.files()
            .apply(&id, &[file("src/a.ts", "h1")], &[])
            .unwrap();
        db.connection()
            .execute("DELETE FROM projects WHERE id = ?1", params![id.as_str()])
            .unwrap();
        assert_eq!(db.files().count(&id).unwrap(), 0);
    }
}
