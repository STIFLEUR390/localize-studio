use std::fs;
use std::process::{Command, Output};

fn localize(dir: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_localize"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("localize doit se lancer")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn init_index_status_and_incremental_flow() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/app.ts"), "export const a = 1;\n").unwrap();
    fs::write(dir.path().join("README.md"), "# démo\n").unwrap();
    fs::write(dir.path().join(".gitignore"), "*.log\n").unwrap();
    fs::write(dir.path().join("debug.log"), "bruit\n").unwrap();

    let init = localize(dir.path(), &["init"]);
    assert!(init.status.success());
    assert!(stdout(&init).contains("Projet initialisé"));

    let first = localize(dir.path(), &["index"]);
    assert!(first.status.success());
    assert!(stdout(&first).contains("Indexation complète"));
    assert!(stdout(&first).contains("debug.log"));

    let second = localize(dir.path(), &["index"]);
    assert!(second.status.success());
    assert!(stdout(&second).contains("Indexation incrémentale"));

    let status = localize(dir.path(), &["status", "--json"]);
    assert!(status.status.success());
    let value: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert!(value["file_count"].as_u64().unwrap() >= 2);
    assert!(value["last_run"].is_object());

    let explained = localize(dir.path(), &["explain-ignore", "debug.log"]);
    assert!(explained.status.success());
    assert!(stdout(&explained).contains("exclu par .gitignore"));
}

#[test]
fn missing_config_exits_with_configuration_code() {
    let dir = tempfile::tempdir().unwrap();
    let output = localize(dir.path(), &["status"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("localize init"));
}

#[test]
fn config_set_persists_and_prints_json() {
    let dir = tempfile::tempdir().unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());

    let output = localize(
        dir.path(),
        &["config", "--json", "set", "target-locales", "fr,de"],
    );
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["target_locales"].as_array().unwrap().len(), 2);
    assert!(dir.path().join(".localize/config.json").is_file());
}
