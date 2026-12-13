use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

fn mcp(requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_localize-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("localize-mcp doit se lancer");
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for request in requests {
            writeln!(stdin, "{request}").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("réponse JSON-RPC"))
        .collect()
}

fn response(responses: &[Value], id: u64) -> &Value {
    responses
        .iter()
        .find(|response| response["id"] == id)
        .unwrap_or_else(|| panic!("réponse {id} absente : {responses:?}"))
}

fn tool_value(response: &Value) -> Value {
    let result = &response["result"];
    assert_eq!(result["isError"], false, "{result}");
    result["structuredContent"].clone()
}

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    localize_application::init_project(dir.path(), localize_application::InitOptions::default())
        .unwrap();
    std::fs::create_dir_all(dir.path().join("locales")).unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("locales/en.json"),
        r#"{"home":{"title":"Home"},"missing":{"key":"Missing"}}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join("locales/fr.json"),
        r#"{"home":{"title":"Accueil"}}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join("src/app.ts"),
        "t('home.title'); t('missing.key');\n",
    )
    .unwrap();
    dir
}

#[test]
fn full_mcp_flow_reads_validates_and_requires_approval() {
    let dir = project();
    let root = dir.path().to_string_lossy().into_owned();
    let responses = mcp(&[
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"index_project","arguments":{"root":root,"full":true}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"project_status","arguments":{"root":root}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"find_untranslated_strings","arguments":{"root":root,"locale":"fr"}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"validate_project","arguments":{"root":root}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"preview_change_plan","arguments":{"root":root,"file":"locales/fr.json","key":"home.title","value":"Bienvenue"}}}),
    ]);

    assert_eq!(responses.len(), 7);
    assert_eq!(
        response(&responses, 1)["result"]["serverInfo"]["name"],
        "localize-studio"
    );
    let tools = response(&responses, 2)["result"]["tools"]
        .as_array()
        .unwrap();
    assert!(tools
        .iter()
        .any(|tool| tool["name"] == "preview_change_plan"));

    let indexed = tool_value(response(&responses, 3));
    assert!(indexed["summary"]["files_indexed"].as_u64().unwrap() >= 3);
    let status = tool_value(response(&responses, 4));
    assert!(status["file_count"].as_u64().unwrap() >= 3);

    let missing = tool_value(response(&responses, 5));
    assert_eq!(missing["locale"], "fr");
    assert_eq!(missing["count"], 1);
    assert_eq!(missing["items"][0]["key"], "missing.key");

    let validation = tool_value(response(&responses, 6));
    assert!(validation["issues"].is_array());

    let plan = tool_value(response(&responses, 7));
    let hash = plan["precondition_hash"].as_str().unwrap().to_string();
    assert!(plan["diff"].as_str().unwrap().contains("Bienvenue"));

    let responses = mcp(&[
        json!({"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"apply_change_plan","arguments":{"root":root,"file":"locales/fr.json","key":"home.title","value":"Bienvenue","hash":hash,"confirm":false}}}),
        json!({"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"apply_change_plan","arguments":{"root":root,"file":"locales/fr.json","key":"home.title","value":"Bienvenue","hash":hash,"confirm":true}}}),
    ]);
    assert_eq!(response(&responses, 10)["result"]["isError"], true);
    assert_eq!(response(&responses, 11)["result"]["isError"], false);
    assert!(std::fs::read_to_string(dir.path().join("locales/fr.json"))
        .unwrap()
        .contains("Bienvenue"));
}
