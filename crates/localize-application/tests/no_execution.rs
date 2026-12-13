use std::fs;
use std::path::{Path, PathBuf};

/// Crates qui lisent du code non fiable. Aucun processus n'y est autorisé.
const CORE_CRATES: &[&str] = &[
    "localize-domain",
    "localize-indexer",
    "localize-extractors",
    "localize-resources",
    "localize-qa",
    "localize-writer",
    "localize-context",
    "localize-providers",
    "localize-translation",
    "localize-application",
];

#[test]
fn core_crates_never_spawn_processes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for krate in CORE_CRATES {
        walk(&root.join("crates").join(krate).join("src"), &mut files);
    }
    assert!(!files.is_empty(), "aucun fichier source trouvé");

    let mut violations = Vec::new();
    for path in files {
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        if content.contains("Command::new") || content.contains("process::Command") {
            violations.push(path.clone());
        }
    }
    assert!(
        violations.is_empty(),
        "exécution de processus interdite dans les crates d'analyse : {violations:?}"
    );
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, files);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            files.push(path);
        }
    }
}
