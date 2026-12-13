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
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["command"], "status");
    assert_eq!(value["ok"], true);
    assert!(value["data"]["file_count"].as_u64().unwrap() >= 2);
    assert!(value["data"]["last_run"].is_object());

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
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["data"]["target_locales"].as_array().unwrap().len(), 2);
    assert!(dir.path().join(".localize/config.json").is_file());
}

#[test]
fn validate_reports_key_issues_with_exit_code_three() {
    let dir = tempfile::tempdir().unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());
    fs::create_dir_all(dir.path().join("locales")).unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("locales/en.json"),
        "{\"home\":{\"title\":\"Home\"},\"bad..key\":\"Bad\"}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("locales/fr.json"),
        "{\"home\":{\"title\":\"Accueil\"}}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/app.ts"),
        "const a = t('home.title');\n",
    )
    .unwrap();
    assert!(localize(dir.path(), &["index"]).status.success());

    let output = localize(dir.path(), &["validate", "--json"]);
    assert_eq!(output.status.code(), Some(3));
    let issues: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(issues["command"], "validate");
    assert!(issues["data"]
        .as_array()
        .unwrap()
        .iter()
        .any(|issue| issue["rule_id"] == "invalid-key"));
}

#[test]
fn scan_reports_coverage_after_index() {
    let dir = tempfile::tempdir().unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());
    fs::create_dir_all(dir.path().join("locales")).unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("locales/en.json"),
        "{\"home\":{\"title\":\"Home\"}}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/app.ts"),
        "const a = t('home.title');\nconst b = \"Hello world\";\n",
    )
    .unwrap();
    assert!(localize(dir.path(), &["index"]).status.success());

    let scan = localize(dir.path(), &["scan", "--json"]);
    assert!(scan.status.success());
    let value: serde_json::Value = serde_json::from_slice(&scan.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["data"]["coverage"]["resource_keys"], 1);
    assert_eq!(value["data"]["coverage"]["resolved_usages"], 1);
    assert!(value["data"]["coverage"]["hardcoded"].as_u64().unwrap() >= 1);

    let human = localize(dir.path(), &["scan"]);
    assert!(human.status.success());
    assert!(stdout(&human).contains("couverture en"));
}

#[test]
fn resources_export_preview_and_write_flow() {
    let dir = tempfile::tempdir().unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());
    fs::write(
        dir.path().join("fr.json"),
        "{\"home\":{\"title\":\"Accueil\"}}\n",
    )
    .unwrap();

    let exported = localize(dir.path(), &["resources", "export", "fr.json"]);
    assert!(exported.status.success());
    let value: serde_json::Value = serde_json::from_slice(&exported.stdout).unwrap();
    assert_eq!(value["home"]["title"], "Accueil");

    let preview = localize(
        dir.path(),
        &["resources", "set", "fr.json", "home.title", "Bienvenue"],
    );
    assert!(preview.status.success());
    assert!(stdout(&preview).contains("- home.title : Accueil"));
    assert!(fs::read_to_string(dir.path().join("fr.json"))
        .unwrap()
        .contains("Accueil"));

    let written = localize(
        dir.path(),
        &[
            "resources",
            "set",
            "fr.json",
            "home.title",
            "Bienvenue",
            "--write",
        ],
    );
    assert!(written.status.success());
    assert!(fs::read_to_string(dir.path().join("fr.json"))
        .unwrap()
        .contains("Bienvenue"));

    assert!(localize(dir.path(), &["resources", "validate", "fr.json"])
        .status
        .success());
}

#[test]
fn resources_refuse_paths_outside_the_project() {
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("project");
    fs::create_dir_all(&dir).unwrap();
    assert!(localize(&dir, &["init"]).status.success());
    let outside = parent.path().join("outside.json");
    fs::write(&outside, "{\"a\":\"b\"}\n").unwrap();
    let before = fs::read_to_string(&outside).unwrap();

    let write = localize(
        &dir,
        &[
            "resources",
            "set",
            "../outside.json",
            "a",
            "hacked",
            "--write",
        ],
    );
    assert!(!write.status.success());
    assert_eq!(fs::read_to_string(&outside).unwrap(), before);

    let export = localize(&dir, &["resources", "export", "../outside.json"]);
    assert!(!export.status.success());
}

#[test]
fn memory_add_search_and_list_flow() {
    let dir = tempfile::tempdir().unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());

    let added = localize(
        dir.path(),
        &[
            "memory", "add", "Home", "Accueil", "--locale", "fr", "--json",
        ],
    );
    assert!(added.status.success());
    assert_eq!(envelope_value(&added)["command"], "memory.add");

    let found = localize(
        dir.path(),
        &["memory", "search", "Home", "--locale", "fr", "--json"],
    );
    assert!(found.status.success());
    let hit = &envelope_value(&found)["data"];
    assert_eq!(hit["entry"]["target_text"], "Accueil");
    assert_eq!(hit["score"], 100);

    let listed = localize(dir.path(), &["memory", "list", "--json"]);
    assert_eq!(envelope_value(&listed)["data"].as_array().unwrap().len(), 1);
}

fn envelope_value(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn report_and_ci_emit_versioned_json() {
    let dir = tempfile::tempdir().unwrap();
    assert!(localize(dir.path(), &["init"]).status.success());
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
    fs::write(dir.path().join("src/app.ts"), "t('home.title');\n").unwrap();

    let ci = localize(dir.path(), &["ci", "--json"]);
    assert_eq!(
        ci.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ci.stderr)
    );
    let value = envelope_value(&ci);
    assert_eq!(value["command"], "ci");
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["errors"], 0);

    let report = localize(dir.path(), &["report", "--json"]);
    assert!(report.status.success());
    let value = envelope_value(&report);
    assert_eq!(value["command"], "report");
    assert_eq!(value["data"]["resource_keys"], 2);
    assert_eq!(value["data"]["errors"], 0);
}

#[test]
fn share_moves_memory_between_projects_explicitly() {
    let source = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    assert!(localize(source.path(), &["init"]).status.success());
    assert!(localize(target.path(), &["init"]).status.success());
    assert!(localize(
        source.path(),
        &["memory", "add", "Home", "Accueil", "--locale", "fr"],
    )
    .status
    .success());

    let bundle = source.path().join("share.json");
    let exported = localize(
        source.path(),
        &["share", "export", bundle.to_str().unwrap(), "--json"],
    );
    assert!(exported.status.success());

    let imported = localize(
        target.path(),
        &["share", "import", bundle.to_str().unwrap(), "--json"],
    );
    assert!(imported.status.success());
    assert_eq!(envelope_value(&imported)["data"]["memory"], 1);

    let found = localize(
        target.path(),
        &["memory", "search", "Home", "--locale", "fr", "--json"],
    );
    assert_eq!(
        envelope_value(&found)["data"]["entry"]["target_text"],
        "Accueil"
    );
}
