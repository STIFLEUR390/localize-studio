use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn localize(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_localize"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("localize doit se lancer")
}

fn envelope(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "sortie JSON invalide ({error}) : {}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("locales")).unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("locales/en.json"),
        "{\"home\":{\"title\":\"Home\"}}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("locales/fr.json"),
        "{\"home\":{\"title\":\"Accueil\"}}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/app.ts"),
        "const title = t('home.title');\n",
    )
    .unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());
    dir
}

#[test]
fn agent_flow_preview_apply_rollback() {
    let dir = project();

    let indexed = localize(dir.path(), &["index", "--json"]);
    assert!(indexed.status.success());
    let value = envelope(&indexed);
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["command"], "index");
    assert_eq!(value["ok"], true);
    assert!(value["data"]["summary"]["files_seen"].as_u64().unwrap() >= 3);

    let scanned = localize(dir.path(), &["scan", "--json"]);
    assert!(scanned.status.success());
    assert_eq!(envelope(&scanned)["data"]["coverage"]["resolved_usages"], 1);

    let validated = localize(dir.path(), &["validate", "--json"]);
    assert_eq!(validated.status.code(), Some(0));
    assert_eq!(envelope(&validated)["data"].as_array().unwrap().len(), 0);

    let preview = localize(
        dir.path(),
        &[
            "plan",
            "preview",
            "locales/fr.json",
            "home.title",
            "Bienvenue",
            "--json",
        ],
    );
    assert!(preview.status.success());
    let plan = envelope(&preview);
    let hash = plan["data"]["precondition_hash"].as_str().unwrap().to_string();
    assert!(plan["data"]["diff"]
        .as_str()
        .unwrap()
        .contains("Bienvenue"));
    assert!(fs::read_to_string(dir.path().join("locales/fr.json"))
        .unwrap()
        .contains("Accueil"));

    let applied = localize(
        dir.path(),
        &[
            "plan",
            "apply",
            "locales/fr.json",
            "home.title",
            "Bienvenue",
            "--hash",
            &hash,
            "--json",
        ],
    );
    assert!(applied.status.success());
    let applied_value = envelope(&applied);
    let backup = applied_value["data"]["backup_path"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(fs::read_to_string(dir.path().join("locales/fr.json"))
        .unwrap()
        .contains("Bienvenue"));

    let restored = localize(
        dir.path(),
        &["rollback", &backup, "locales/fr.json", "--json"],
    );
    assert!(restored.status.success());
    assert!(fs::read_to_string(dir.path().join("locales/fr.json"))
        .unwrap()
        .contains("Accueil"));
}

#[test]
fn stale_hash_and_outside_paths_are_refused() {
    let dir = project();
    assert!(localize(dir.path(), &["index"]).status.success());

    let stale = localize(
        dir.path(),
        &[
            "plan",
            "apply",
            "locales/fr.json",
            "home.title",
            "Bienvenue",
            "--hash",
            "deadbeef",
            "--json",
        ],
    );
    assert_eq!(stale.status.code(), Some(1));
    let value = envelope(&stale);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "write_refused");

    let outside = localize(
        dir.path(),
        &[
            "plan",
            "preview",
            "../outside.json",
            "a",
            "b",
            "--json",
        ],
    );
    assert!(!outside.status.success());
    assert_eq!(envelope(&outside)["ok"], false);
    assert!(fs::read_to_string(dir.path().join("locales/fr.json"))
        .unwrap()
        .contains("Accueil"));
}

#[test]
fn commands_do_not_read_stdin() {
    let dir = project();
    let output = localize(dir.path(), &["index", "--json"]);
    assert!(output.status.success());
}
