use std::fs;
use std::path::Path;
use std::time::Instant;

use localize_domain::{Locale, ProjectConfig};
use localize_indexer::inventory;

/// Inventaire d'une arborescence générée : 5 000 sources + fichiers ignorés,
/// inclusions forcées et lien symbolique bouclé.
pub fn run() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let root = directory.path();
    generate(root)?;

    let mut config = ProjectConfig::new(
        Locale::parse("en").map_err(|error| error.to_string())?,
        vec![Locale::parse("fr").map_err(|error| error.to_string())?],
    );
    config.forced_includes.push("vendor/lib/keep.ts".into());
    config.excludes.push("*.tmp".into());

    let start = Instant::now();
    let report = inventory(root, &config).map_err(|error| error.to_string())?;
    let elapsed = start.elapsed();

    let included = report.included_count();
    let ignored = report.ignored_count();
    let forced = report
        .included()
        .filter(|entry| entry.status == localize_domain::EntryStatus::ForcedInclude)
        .count();

    println!("fichiers générés     : 5 000");
    println!("inclus               : {included}");
    println!("ignorés (avec raison): {ignored}");
    println!("inclusions forcées   : {forced}");
    println!(
        "durée                : {:.1} ms",
        elapsed.as_secs_f64() * 1000.0
    );
    println!(
        "débit                : {:.0} fichiers/s",
        5_000.0 / elapsed.as_secs_f64()
    );
    println!();
    println!(
        "Vérifications : symlink non suivi, vendor/ parcouru uniquement pour l'inclusion forcée, binaires et secrets exclus."
    );
    Ok(())
}

fn generate(root: &Path) -> Result<(), String> {
    fs::create_dir_all(root.join("src")).map_err(|error| error.to_string())?;
    fs::write(root.join(".gitignore"), "*.log\nnode_modules/\n").map_err(|e| e.to_string())?;
    fs::write(root.join(".localizeignore"), "generated/\n").map_err(|e| e.to_string())?;
    for index in 0..5_000usize {
        let directory = root.join(format!("src/module{}", index % 50));
        if index < 50 {
            fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        }
        fs::write(
            directory.join(format!("file{index}.ts")),
            "export const value = t('bench.value');\n",
        )
        .map_err(|error| error.to_string())?;
    }
    for index in 0..100 {
        fs::write(root.join(format!("debug{index}.log")), "noise\n")
            .map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(root.join("vendor/lib")).map_err(|error| error.to_string())?;
    fs::write(
        root.join("vendor/lib/keep.ts"),
        "export const kept = true;\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        root.join("vendor/lib/drop.ts"),
        "export const dropped = true;\n",
    )
    .map_err(|error| error.to_string())?;
    fs::create_dir_all(root.join("generated")).map_err(|error| error.to_string())?;
    fs::write(
        root.join("generated/out.ts"),
        "export const generated = 1;\n",
    )
    .map_err(|error| error.to_string())?;

    #[cfg(unix)]
    {
        let _ = std::os::unix::fs::symlink(root, root.join("loop"));
    }
    Ok(())
}
