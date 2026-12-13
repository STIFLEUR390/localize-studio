use std::fs;
use std::hint::black_box;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use localize_domain::FileLanguage;
use localize_extractors::extract_file;

#[derive(Clone, Copy)]
enum BenchLanguage {
    JavaScript,
    TypeScript,
    Tsx,
}

/// Compare le temps de parsing Tree-sitter au scanner d'extraction sur le même
/// corpus JS/TS (les fichiers Vue sont hors mesure : Tree-sitter HTML non inclus).
pub fn run(fixtures: &Path, iterations: usize) -> Result<(), String> {
    let mut paths = Vec::new();
    collect(fixtures, &mut paths).map_err(|error| error.to_string())?;
    if paths.is_empty() {
        return Err(format!("aucun fichier JS/TS dans {}", fixtures.display()));
    }

    let mut files = Vec::new();
    for path in &paths {
        let source = fs::read_to_string(path).map_err(|error| error.to_string())?;
        files.push((path.clone(), bench_language(path), source));
    }
    let total_bytes: usize = files.iter().map(|(_, _, source)| source.len()).sum();

    let mut javascript = tree_sitter::Parser::new();
    javascript
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .map_err(|error| error.to_string())?;
    let mut typescript = tree_sitter::Parser::new();
    typescript
        .set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
        .map_err(|error| error.to_string())?;
    let mut tsx = tree_sitter::Parser::new();
    tsx.set_language(&tree_sitter_typescript::LANGUAGE_TSX.into())
        .map_err(|error| error.to_string())?;

    // Chauffe des parseurs et du scanner.
    parse_all(&files, &mut javascript, &mut typescript, &mut tsx);
    extract_all(fixtures, &files);

    let parse_start = Instant::now();
    for _ in 0..iterations {
        black_box(parse_all(
            &files,
            &mut javascript,
            &mut typescript,
            &mut tsx,
        ));
    }
    let parse_time = parse_start.elapsed();

    let extract_start = Instant::now();
    for _ in 0..iterations {
        black_box(extract_all(fixtures, &files));
    }
    let extract_time = extract_start.elapsed();

    println!("fichiers JS/TS : {}", files.len());
    println!("octets         : {total_bytes}");
    println!("itérations     : {iterations}");
    print_row("tree-sitter (parse)", parse_time, total_bytes, iterations);
    print_row(
        "scanner (extraction)",
        extract_time,
        total_bytes,
        iterations,
    );
    println!();
    println!(
        "ratio extraction/parse : {:.2}x",
        extract_time.as_secs_f64() / parse_time.as_secs_f64()
    );
    println!(
        "Note : Tree-sitter produit un AST, le scanner produit des candidats ; le parse seul ne fait pas l'extraction."
    );
    Ok(())
}

fn parse_all(
    files: &[(PathBuf, BenchLanguage, String)],
    javascript: &mut tree_sitter::Parser,
    typescript: &mut tree_sitter::Parser,
    tsx: &mut tree_sitter::Parser,
) -> usize {
    let mut nodes = 0usize;
    for (_, language, source) in files {
        let parser = match language {
            BenchLanguage::TypeScript => &mut *typescript,
            BenchLanguage::Tsx => &mut *tsx,
            BenchLanguage::JavaScript => &mut *javascript,
        };
        if let Some(tree) = parser.parse(source, None) {
            nodes += tree.root_node().descendant_count();
        }
    }
    nodes
}

fn extract_all(fixtures: &Path, files: &[(PathBuf, BenchLanguage, String)]) -> usize {
    let mut candidates = 0usize;
    for (path, language, _) in files {
        let relative = path
            .strip_prefix(fixtures)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        if let Ok(output) = extract_file(fixtures, &relative, file_language(*language)) {
            candidates += output.candidates.len() + output.usages.len();
        }
    }
    candidates
}

fn bench_language(path: &Path) -> BenchLanguage {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
    {
        "tsx" => BenchLanguage::Tsx,
        "ts" | "mts" | "cts" => BenchLanguage::TypeScript,
        _ => BenchLanguage::JavaScript,
    }
}

fn file_language(language: BenchLanguage) -> FileLanguage {
    match language {
        BenchLanguage::JavaScript => FileLanguage::JavaScript,
        BenchLanguage::TypeScript | BenchLanguage::Tsx => FileLanguage::TypeScript,
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, out)?;
        } else if matches!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("js" | "jsx" | "ts" | "tsx" | "mts" | "cts")
        ) {
            out.push(path);
        }
    }
    Ok(())
}

fn print_row(label: &str, duration: Duration, bytes: usize, iterations: usize) {
    let total_ms = duration.as_secs_f64() * 1000.0;
    let per_iteration = total_ms / iterations as f64;
    let megabytes = bytes as f64 / 1_048_576.0;
    let throughput = megabytes * iterations as f64 / duration.as_secs_f64();
    println!(
        "{label:22} : {per_iteration:8.2} ms/it · {total_ms:8.2} ms total · {throughput:8.1} Mo/s"
    );
}
