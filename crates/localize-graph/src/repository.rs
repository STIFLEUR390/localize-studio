use std::collections::BTreeSet;

use rusqlite::{params, Connection, OptionalExtension};

use localize_domain::{FileRecord, ProjectId};
use localize_storage::{Database, StorageError};

use crate::{EdgeKind, GraphEdge, GraphNode, NodeKind};

/// Accès au graphe stocké dans le même index SQLite que le projet.
pub struct GraphRepository<'a> {
    conn: &'a Connection,
}

impl<'a> GraphRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self {
            conn: database.connection(),
        }
    }

    pub fn upsert_node(
        &self,
        project_id: &ProjectId,
        kind: NodeKind,
        ref_id: &str,
        label: &str,
    ) -> Result<GraphNode, StorageError> {
        upsert_node_on(self.conn, project_id, kind, ref_id, label)
    }

    pub fn add_edge(
        &self,
        project_id: &ProjectId,
        source_id: i64,
        target_id: i64,
        kind: EdgeKind,
    ) -> Result<GraphEdge, StorageError> {
        add_edge_on(self.conn, project_id, source_id, target_id, kind)
    }

    /// Réconcilie la containment projet → fichiers avec l'index courant.
    ///
    /// Les nœuds de fichiers disparus sont supprimés (arêtes en cascade).
    pub fn sync_project_files(
        &self,
        project_id: &ProjectId,
        files: &[FileRecord],
    ) -> Result<usize, StorageError> {
        let transaction = self.conn.unchecked_transaction()?;
        let project = upsert_node_on(
            &transaction,
            project_id,
            NodeKind::Project,
            project_id.as_str(),
            project_id.as_str(),
        )?;

        let mut current = BTreeSet::new();
        for file in files {
            current.insert(file.path.as_str());
            let node = upsert_node_on(
                &transaction,
                project_id,
                NodeKind::File,
                &file.path,
                &file.path,
            )?;
            add_edge_on(
                &transaction,
                project_id,
                project.id,
                node.id,
                EdgeKind::Contains,
            )?;
        }

        let stale: Vec<i64> = {
            let mut statement = transaction.prepare(
                "SELECT id, ref_id FROM graph_nodes
                 WHERE project_id = ?1 AND kind = ?2",
            )?;
            let rows = statement.query_map(
                params![project_id.as_str(), NodeKind::File.as_str()],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
            )?;
            let mut stale = Vec::new();
            for row in rows {
                let (id, ref_id) = row?;
                if !current.contains(ref_id.as_str()) {
                    stale.push(id);
                }
            }
            stale
        };
        {
            let mut statement = transaction.prepare("DELETE FROM graph_nodes WHERE id = ?1")?;
            for id in &stale {
                statement.execute(params![id])?;
            }
        }
        transaction.commit()?;
        Ok(files.len())
    }

    pub fn find_node(
        &self,
        project_id: &ProjectId,
        kind: NodeKind,
        ref_id: &str,
    ) -> Result<Option<GraphNode>, StorageError> {
        self.conn
            .query_row(
                "SELECT id, kind, ref_id, label FROM graph_nodes
                 WHERE project_id = ?1 AND kind = ?2 AND ref_id = ?3",
                params![project_id.as_str(), kind.as_str(), ref_id],
                |row| map_node(row, project_id),
            )
            .optional()
            .map_err(StorageError::from)
    }

    /// Enfants d'un nœud, triés par `ref_id`.
    pub fn children(&self, node_id: i64) -> Result<Vec<(GraphNode, EdgeKind)>, StorageError> {
        let mut statement = self.conn.prepare(
            "SELECT n.id, n.project_id, n.kind, n.ref_id, n.label, e.kind
             FROM graph_edges e
             JOIN graph_nodes n ON n.id = e.target_id
             WHERE e.source_id = ?1
             ORDER BY n.ref_id",
        )?;
        let rows = statement.query_map(params![node_id], |row| {
            let project: String = row.get(1)?;
            let project_id = ProjectId::parse(project).map_err(|_| {
                rusqlite::Error::InvalidColumnType(
                    1,
                    "project_id".into(),
                    rusqlite::types::Type::Text,
                )
            })?;
            let node_kind: String = row.get(2)?;
            let kind = NodeKind::parse(&node_kind).ok_or_else(|| {
                rusqlite::Error::InvalidColumnType(2, "kind".into(), rusqlite::types::Type::Text)
            })?;
            let edge_kind: String = row.get(5)?;
            let edge_kind = EdgeKind::parse(&edge_kind).ok_or_else(|| {
                rusqlite::Error::InvalidColumnType(5, "kind".into(), rusqlite::types::Type::Text)
            })?;
            Ok((
                GraphNode {
                    id: row.get(0)?,
                    project_id,
                    kind,
                    ref_id: row.get(3)?,
                    label: row.get(4)?,
                },
                edge_kind,
            ))
        })?;
        rows.collect::<Result<_, _>>().map_err(StorageError::from)
    }

    pub fn count_nodes(&self, project_id: &ProjectId) -> Result<u64, StorageError> {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM graph_nodes WHERE project_id = ?1",
                params![project_id.as_str()],
                |row| row.get(0),
            )
            .map_err(StorageError::from)
    }

    pub fn count_edges(&self, project_id: &ProjectId) -> Result<u64, StorageError> {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM graph_edges WHERE project_id = ?1",
                params![project_id.as_str()],
                |row| row.get(0),
            )
            .map_err(StorageError::from)
    }
}

fn map_node(row: &rusqlite::Row<'_>, project_id: &ProjectId) -> rusqlite::Result<GraphNode> {
    let kind: String = row.get(1)?;
    let kind = NodeKind::parse(&kind).ok_or_else(|| {
        rusqlite::Error::InvalidColumnType(1, "kind".into(), rusqlite::types::Type::Text)
    })?;
    Ok(GraphNode {
        id: row.get(0)?,
        project_id: project_id.clone(),
        kind,
        ref_id: row.get(2)?,
        label: row.get(3)?,
    })
}

fn upsert_node_on(
    conn: &Connection,
    project_id: &ProjectId,
    kind: NodeKind,
    ref_id: &str,
    label: &str,
) -> Result<GraphNode, StorageError> {
    conn.execute(
        "INSERT INTO graph_nodes (project_id, kind, ref_id, label)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(project_id, kind, ref_id) DO UPDATE SET label = excluded.label",
        params![project_id.as_str(), kind.as_str(), ref_id, label],
    )?;
    let id: i64 = conn.query_row(
        "SELECT id FROM graph_nodes WHERE project_id = ?1 AND kind = ?2 AND ref_id = ?3",
        params![project_id.as_str(), kind.as_str(), ref_id],
        |row| row.get(0),
    )?;
    Ok(GraphNode {
        id,
        project_id: project_id.clone(),
        kind,
        ref_id: ref_id.to_string(),
        label: label.to_string(),
    })
}

fn add_edge_on(
    conn: &Connection,
    project_id: &ProjectId,
    source_id: i64,
    target_id: i64,
    kind: EdgeKind,
) -> Result<GraphEdge, StorageError> {
    conn.execute(
        "INSERT INTO graph_edges (project_id, source_id, target_id, kind)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(project_id, source_id, target_id, kind) DO NOTHING",
        params![project_id.as_str(), source_id, target_id, kind.as_str()],
    )?;
    let id: i64 = conn.query_row(
        "SELECT id FROM graph_edges
         WHERE project_id = ?1 AND source_id = ?2 AND target_id = ?3 AND kind = ?4",
        params![project_id.as_str(), source_id, target_id, kind.as_str()],
        |row| row.get(0),
    )?;
    Ok(GraphEdge {
        id,
        source_id,
        target_id,
        kind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{FileKind, FileLanguage, Project};
    use localize_storage::ProjectRecord;

    fn setup() -> (Database, ProjectId) {
        let database = Database::open_in_memory().unwrap();
        let project_id = ProjectId::parse("p_1").unwrap();
        database
            .projects()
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
        (database, project_id)
    }

    fn file(path: &str) -> FileRecord {
        FileRecord {
            path: path.into(),
            kind: FileKind::Source,
            language: FileLanguage::TypeScript,
            size: 1,
            content_hash: "h".into(),
            last_indexed_at: 1,
        }
    }

    #[test]
    fn syncs_containment_and_prunes_deleted_files() {
        let (database, project_id) = setup();
        let graph = GraphRepository::new(&database);

        graph
            .sync_project_files(&project_id, &[file("src/a.ts"), file("src/b.ts")])
            .unwrap();
        assert_eq!(graph.count_nodes(&project_id).unwrap(), 3);
        assert_eq!(graph.count_edges(&project_id).unwrap(), 2);

        let project = graph
            .find_node(&project_id, NodeKind::Project, project_id.as_str())
            .unwrap()
            .unwrap();
        let children = graph.children(project.id).unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].0.ref_id, "src/a.ts");
        assert_eq!(children[0].1, EdgeKind::Contains);

        graph
            .sync_project_files(&project_id, &[file("src/a.ts")])
            .unwrap();
        assert_eq!(graph.count_nodes(&project_id).unwrap(), 2);
        assert_eq!(graph.count_edges(&project_id).unwrap(), 1);
        assert!(graph
            .find_node(&project_id, NodeKind::File, "src/b.ts")
            .unwrap()
            .is_none());
    }
}
