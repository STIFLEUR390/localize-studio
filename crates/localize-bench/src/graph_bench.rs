use std::hint::black_box;
use std::time::Instant;

use localize_domain::{FileKind, FileLanguage, FileRecord, Project, ProjectId};
use localize_graph::{GraphRepository, NodeKind};
use localize_storage::{Database, ProjectRecord};
use petgraph::graph::DiGraph;
use petgraph::visit::Bfs;

const FILES: usize = 5_000;
const LOOKUPS: usize = 200;

/// Compare le graphe SQLite (nœuds + arêtes + FTS5) à un graphe dédié en
/// mémoire (petgraph). Le premier est persistant, le second doit être reconstruit
/// à chaque démarrage.
pub fn run() -> Result<(), String> {
    let database = Database::open_in_memory().map_err(|error| error.to_string())?;
    let project_id = ProjectId::parse("p_bench").map_err(|error| error.to_string())?;
    database
        .projects()
        .upsert(&ProjectRecord {
            project: Project {
                id: project_id.clone(),
                root_path: "/tmp/bench".into(),
                config_version: 1,
                created_at: 0,
                updated_at: 0,
            },
            source_locale: "en".into(),
            target_locales: vec!["fr".into()],
            config_fingerprint: "bench".into(),
        })
        .map_err(|error| error.to_string())?;

    let files: Vec<FileRecord> = (0..FILES)
        .map(|index| FileRecord {
            path: format!("src/module{index}/file{index}.ts"),
            kind: FileKind::Source,
            language: FileLanguage::TypeScript,
            size: 10,
            content_hash: format!("hash{index}"),
            last_indexed_at: 0,
        })
        .collect();

    let graph = GraphRepository::new(&database);
    let start = Instant::now();
    graph
        .sync_project_files(&project_id, &files)
        .map_err(|error| error.to_string())?;
    let sqlite_build = start.elapsed();

    let project_node = graph
        .find_node(&project_id, NodeKind::Project, project_id.as_str())
        .map_err(|error| error.to_string())?
        .ok_or("nœud projet absent")?;

    let start = Instant::now();
    for _ in 0..LOOKUPS {
        black_box(
            graph
                .children(project_node.id)
                .map_err(|error| error.to_string())?,
        );
    }
    let sqlite_lookup = start.elapsed();

    // FTS5 : recherche plein texte des chemins.
    database
        .connection()
        .execute_batch("CREATE VIRTUAL TABLE bench_fts USING fts5(path);")
        .map_err(|error| error.to_string())?;
    let start = Instant::now();
    {
        let transaction = database
            .connection()
            .unchecked_transaction()
            .map_err(|error| error.to_string())?;
        {
            let mut insert = transaction
                .prepare("INSERT INTO bench_fts (path) VALUES (?1)")
                .map_err(|error| error.to_string())?;
            for file in &files {
                insert
                    .execute([&file.path])
                    .map_err(|error| error.to_string())?;
            }
        }
        transaction.commit().map_err(|error| error.to_string())?;
    }
    let fts_build = start.elapsed();

    let start = Instant::now();
    for _ in 0..LOOKUPS {
        let mut statement = database
            .connection()
            .prepare("SELECT path FROM bench_fts WHERE bench_fts MATCH ?1 LIMIT 20")
            .map_err(|error| error.to_string())?;
        let rows: Vec<String> = statement
            .query_map(["file12"], |row| row.get(0))
            .map_err(|error| error.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|error| error.to_string())?;
        black_box(rows);
    }
    let fts_lookup = start.elapsed();

    // Graphe dédié en mémoire.
    let start = Instant::now();
    let mut memory = DiGraph::<String, ()>::new();
    let root = memory.add_node("project".to_string());
    for file in &files {
        let node = memory.add_node(file.path.clone());
        memory.add_edge(root, node, ());
    }
    let memory_build = start.elapsed();

    let start = Instant::now();
    for _ in 0..LOOKUPS {
        let mut bfs = Bfs::new(&memory, root);
        while let Some(node) = bfs.next(&memory) {
            black_box(node);
        }
    }
    let memory_traverse = start.elapsed();

    println!("nœuds/arêtes simulés : {FILES}");
    println!();
    println!("| opération | temps total | par opération |");
    println!("|---|---:|---:|");
    row("SQLite arêtes (construction)", sqlite_build, 1);
    row("SQLite arêtes (voisins)", sqlite_lookup, LOOKUPS);
    row("FTS5 (construction)", fts_build, 1);
    row("FTS5 (recherche)", fts_lookup, LOOKUPS);
    row("petgraph (construction)", memory_build, 1);
    row("petgraph (BFS complet)", memory_traverse, LOOKUPS);
    println!();
    println!(
        "Note : SQLite persiste et requête sans reconstruction ; petgraph est en mémoire et doit être reconstruit. La comparaison porte sur l'ordre de grandeur, pas sur une égalité fonctionnelle."
    );
    Ok(())
}

fn row(label: &str, duration: std::time::Duration, operations: usize) {
    let total_ms = duration.as_secs_f64() * 1000.0;
    println!(
        "| {label} | {total_ms:.2} ms | {:.3} ms |",
        total_ms / operations as f64
    );
}
