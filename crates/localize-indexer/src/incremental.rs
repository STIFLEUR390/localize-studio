use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use localize_domain::{FileKind, FileLanguage, FileRecord, InventoryReport};

use crate::error::IndexerError;
use crate::hashing::hash_file;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexPlan {
    /// Fichiers nouveaux ou modifiés, prêts pour l'index.
    pub upserts: Vec<FileRecord>,
    pub unchanged: usize,
    pub removed: Vec<String>,
}

impl IndexPlan {
    pub fn changed_count(&self) -> usize {
        self.upserts.len()
    }
}

/// Compare l'inventaire courant au snapshot précédent.
///
/// `scope` limite l'indexation à des sous-chemins : hors périmètre, rien n'est
/// supprimé. `previous` vide force une réindexation complète.
///
/// shortcut: tous les fichiers éligibles sont hachés, même inchangés ; ajouter un
/// cache mtime/taille quand les gros dépôts le justifieront.
pub fn plan_index(
    root: &Path,
    report: &InventoryReport,
    previous: &[FileRecord],
    scope: &[String],
    indexed_at: i64,
    force: bool,
) -> Result<IndexPlan, IndexerError> {
    let previous_by_path: BTreeMap<&str, &FileRecord> = if force {
        BTreeMap::new()
    } else {
        previous
            .iter()
            .map(|record| (record.path.as_str(), record))
            .collect()
    };
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut plan = IndexPlan::default();

    for entry in report.included() {
        if !in_scope(&entry.path, scope) {
            continue;
        }
        seen.insert(entry.path.as_str());
        let path = root.join(&entry.path);
        let metadata = fs::metadata(&path).map_err(|source| IndexerError::Io {
            path: path.clone(),
            source,
        })?;
        let hash = hash_file(&path)?;
        let unchanged = previous_by_path
            .get(entry.path.as_str())
            .is_some_and(|record| record.content_hash == hash);
        if unchanged {
            plan.unchanged += 1;
            continue;
        }
        let path_ref = Path::new(&entry.path);
        plan.upserts.push(FileRecord {
            path: entry.path.clone(),
            kind: FileKind::from_path(path_ref),
            language: FileLanguage::from_path(path_ref),
            size: metadata.len(),
            content_hash: hash,
            last_indexed_at: indexed_at,
        });
    }

    for record in previous {
        if seen.contains(record.path.as_str()) {
            continue;
        }
        if in_scope(&record.path, scope) {
            plan.removed.push(record.path.clone());
        }
    }
    Ok(plan)
}

fn in_scope(path: &str, scope: &[String]) -> bool {
    scope.is_empty()
        || scope
            .iter()
            .any(|prefix| path == prefix || path.starts_with(&format!("{prefix}/")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::{Locale, ProjectConfig};
    use std::io::Write;

    fn write(root: &Path, rel: &str, contents: &[u8]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn scan(root: &Path) -> InventoryReport {
        let config = ProjectConfig::new(
            Locale::parse("en").unwrap(),
            vec![Locale::parse("fr").unwrap()],
        );
        crate::inventory(root, &config).unwrap()
    }

    fn plan(root: &Path, previous: &[FileRecord]) -> IndexPlan {
        plan_index(root, &scan(root), previous, &[], 1, false).unwrap()
    }

    fn all_records(plan: &IndexPlan) -> Vec<FileRecord> {
        plan.upserts.clone()
    }

    #[test]
    fn first_run_indexes_everything() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "src/a.ts", b"export const a = 1;\n");
        write(dir.path(), "README.md", b"# hi\n");

        let first = plan(dir.path(), &[]);
        assert_eq!(first.changed_count(), 2);
        assert_eq!(first.unchanged, 0);
        assert!(first.removed.is_empty());
    }

    #[test]
    fn second_run_is_incremental() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "src/a.ts", b"export const a = 1;\n");
        write(dir.path(), "src/b.ts", b"export const b = 2;\n");

        let first = plan(dir.path(), &[]);
        let second = plan(dir.path(), &all_records(&first));
        assert_eq!(second.changed_count(), 0);
        assert_eq!(second.unchanged, 2);
        assert!(second.removed.is_empty());
    }

    #[test]
    fn changed_file_is_reindexed() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "src/a.ts", b"export const a = 1;\n");
        let first = plan(dir.path(), &[]);

        {
            let mut file = std::fs::OpenOptions::new()
                .append(true)
                .open(dir.path().join("src/a.ts"))
                .unwrap();
            writeln!(file, "// changed").unwrap();
        }
        let second = plan(dir.path(), &all_records(&first));
        assert_eq!(second.changed_count(), 1);
        assert_eq!(second.unchanged, 0);
    }

    #[test]
    fn deleted_file_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "src/a.ts", b"export const a = 1;\n");
        write(dir.path(), "src/b.ts", b"export const b = 2;\n");
        let first = plan(dir.path(), &[]);

        fs::remove_file(dir.path().join("src/b.ts")).unwrap();
        let second = plan(dir.path(), &all_records(&first));
        assert_eq!(second.removed, vec!["src/b.ts".to_string()]);
    }

    #[test]
    fn scoped_index_does_not_delete_outside_scope() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "src/a.ts", b"export const a = 1;\n");
        write(dir.path(), "docs/guide.md", b"# guide\n");
        let first = plan(dir.path(), &[]);

        fs::remove_file(dir.path().join("docs/guide.md")).unwrap();
        let report = scan(dir.path());
        let second = plan_index(
            dir.path(),
            &report,
            &all_records(&first),
            &["src".into()],
            2,
            false,
        )
        .unwrap();
        assert!(second.removed.is_empty());
    }
}
