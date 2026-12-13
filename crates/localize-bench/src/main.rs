//! Benchmarks reproductibles de la phase 0.
//!
//! Usage :
//!   cargo run -p localize-bench -- tree-sitter [fixtures]
//!   cargo run -p localize-bench -- graph
//!   cargo run -p localize-bench -- walker
//!
//! Aucun code des fixtures n'est exécuté : uniquement lecture et parsing.

mod graph_bench;
mod tree_sitter_bench;
mod walker_bench;

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "tree-sitter".to_string());
    let fixtures = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("fixtures")
    });

    let result = match command.as_str() {
        "tree-sitter" => tree_sitter_bench::run(&fixtures, 20),
        "graph" => graph_bench::run(),
        "walker" => walker_bench::run(),
        other => {
            eprintln!("commande inconnue : {other}");
            eprintln!("commandes : tree-sitter, graph, walker");
            std::process::exit(2);
        }
    };

    if let Err(error) = result {
        eprintln!("benchmark impossible : {error}");
        std::process::exit(1);
    }
}
