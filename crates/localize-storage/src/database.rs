use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

use crate::error::StorageError;
use crate::extraction::ExtractionRepository;
use crate::files::FileRepository;
use crate::jobs::JobRepository;
use crate::migrations::MIGRATIONS;
use crate::projects::ProjectRepository;
use crate::runs::IndexRunRepository;

/// Connexion SQLite migrée, une par projet.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Ouvre (ou crée) l'index et applique les migrations en attente.
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|source| StorageError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        let conn = Connection::open(path)?;
        let mut database = Self { conn };
        database.configure()?;
        database.migrate()?;
        Ok(database)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let mut database = Self { conn };
        database.configure()?;
        database.migrate()?;
        Ok(database)
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    pub fn projects(&self) -> ProjectRepository<'_> {
        ProjectRepository::new(&self.conn)
    }

    pub fn files(&self) -> FileRepository<'_> {
        FileRepository::new(&self.conn)
    }

    pub fn index_runs(&self) -> IndexRunRepository<'_> {
        IndexRunRepository::new(&self.conn)
    }

    pub fn extraction_runs(&self) -> ExtractionRepository<'_> {
        ExtractionRepository::new(&self.conn)
    }

    pub fn jobs(&self) -> JobRepository<'_> {
        JobRepository::new(&self.conn)
    }

    fn configure(&self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
        )?;
        Ok(())
    }

    fn migrate(&mut self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL
            );",
        )?;
        let applied: Vec<u32> = {
            let mut statement = self.conn.prepare("SELECT version FROM schema_migrations")?;
            let versions = statement
                .query_map([], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            versions
        };
        for (version, sql) in MIGRATIONS {
            if applied.contains(version) {
                continue;
            }
            let transaction = self.conn.transaction()?;
            transaction.execute_batch(sql)?;
            transaction.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                rusqlite::params![version, now_ms()],
            )?;
            transaction.commit()?;
        }
        Ok(())
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_once_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".localize/index.sqlite");

        let first = Database::open(&path).unwrap();
        let versions: i64 = first
            .connection()
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        drop(first);

        let second = Database::open(&path).unwrap();
        let again: i64 = second
            .connection()
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(versions, again);
        assert!(versions > 0);
    }
}
