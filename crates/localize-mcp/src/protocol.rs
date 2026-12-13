use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use localize_application::{
    apply_change, glossary, load_project_profile, open_project, preview_change, project_status,
    run_index, scan_report, suggest_destination, validate_project, AppError, RunIndexOptions,
};
use localize_domain::{Locale, ResourceKey};
use serde::Serialize;
use serde_json::{json, Value};

const PROTOCOL_VERSION: &str = "2024-11-05";

pub fn dispatch_line(line: &str) -> Option<String> {
    let request: Value = serde_json::from_str(line).ok()?;
    dispatch(&request).map(|response| response.to_string())
}

pub fn dispatch(request: &Value) -> Option<Value> {
    let id = request.get("id").cloned()?; // notification : pas de réponse
    let method = request
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let params = request.get("params").cloned().unwrap_or(json!({}));

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL_VERSION),
            "capabilities": { "tools": {} },
            "serverInfo": {
                "name": "localize-studio",
                "version": env!("CARGO_PKG_VERSION"),
            },
            "instructions": "Lecture et validation d'abord. Toute écriture exige preview_change_plan puis apply_change_plan avec le hash et confirm=true. Le code analysé n'est jamais exécuté."
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => Ok(call_tool(&params)),
        _ => Err((-32601, format!("méthode inconnue : {method}"))),
    };

    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message }
        }),
    })
}

fn tools() -> Vec<Value> {
    vec![
        tool(
            "project_status",
            "Statut du projet : fichiers indexés, graphe, dernière indexation.",
            json!({ "root": string_prop("Racine du projet Localize Studio.") }),
            &["root"],
        ),
        tool(
            "index_project",
            "Indexe le projet (incrémental par défaut). Ne modifie aucune ressource.",
            json!({
                "root": string_prop("Racine du projet."),
                "full": { "type": "boolean", "description": "Réindexation complète." }
            }),
            &["root"],
        ),
        tool(
            "scan_project",
            "Dernière analyse : couverture, candidats, usages, ressources.",
            json!({ "root": string_prop("Racine du projet.") }),
            &["root"],
        ),
        tool(
            "find_untranslated_strings",
            "Clés utilisées sans ressource dans la locale cible.",
            json!({
                "root": string_prop("Racine du projet."),
                "locale": string_prop("Locale cible (défaut : première locale cible).")
            }),
            &["root"],
        ),
        tool(
            "get_translation_context",
            "Contexte d'une clé : texte source, valeur cible, usages, glossaire, profil.",
            json!({
                "root": string_prop("Racine du projet."),
                "key": string_prop("Clé de traduction."),
                "locale": string_prop("Locale cible.")
            }),
            &["root", "key", "locale"],
        ),
        tool(
            "validate_project",
            "QA déterministe : erreurs, avertissements et infos avec preuves.",
            json!({ "root": string_prop("Racine du projet.") }),
            &["root"],
        ),
        tool(
            "suggest_translation_destination",
            "Suggère un fichier de ressources et un nom de clé.",
            json!({
                "root": string_prop("Racine du projet."),
                "locale": string_prop("Locale cible."),
                "text": string_prop("Texte ou clé à placer."),
                "key": string_prop("Clé existante, optionnelle.")
            }),
            &["root", "locale", "text"],
        ),
        tool(
            "preview_change_plan",
            "Construit un plan avec diff et hash de précondition, sans écrire.",
            json!({
                "root": string_prop("Racine du projet."),
                "file": string_prop("Fichier de ressources relatif au projet."),
                "key": string_prop("Clé à modifier."),
                "value": string_prop("Nouvelle valeur.")
            }),
            &["root", "file", "key", "value"],
        ),
        tool(
            "apply_change_plan",
            "Applique un changement seulement si hash et confirm=true correspondent.",
            json!({
                "root": string_prop("Racine du projet."),
                "file": string_prop("Fichier de ressources relatif au projet."),
                "key": string_prop("Clé à modifier."),
                "value": string_prop("Nouvelle valeur."),
                "hash": string_prop("Hash renvoyé par preview_change_plan."),
                "confirm": { "type": "boolean", "description": "Approbation explicite." }
            }),
            &["root", "file", "key", "value", "hash", "confirm"],
        ),
    ]
}

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
        }
    })
}

fn string_prop(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn call_tool(params: &Value) -> Value {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    match name {
        "project_status" => with_root(&arguments, project_status),
        "index_project" => {
            let full = arguments
                .get("full")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            with_root(&arguments, |root| {
                run_index(
                    root,
                    RunIndexOptions {
                        full,
                        scope: Vec::new(),
                    },
                )
            })
        }
        "scan_project" => with_root(&arguments, scan_report),
        "find_untranslated_strings" => find_untranslated(&arguments),
        "get_translation_context" => translation_context(&arguments),
        "validate_project" => with_root(&arguments, |root| {
            let issues = validate_project(root)?;
            let errors = issues
                .iter()
                .filter(|issue| issue.severity == localize_domain::Severity::Error)
                .count();
            let warnings = issues
                .iter()
                .filter(|issue| issue.severity == localize_domain::Severity::Warning)
                .count();
            Ok(json!({
                "issues": issues,
                "errors": errors,
                "warnings": warnings,
            }))
        }),
        "suggest_translation_destination" => suggest(&arguments),
        "preview_change_plan" => {
            let file = match string_arg(&arguments, "file") {
                Ok(value) => value,
                Err(error) => return tool_error(error),
            };
            let key = match string_arg(&arguments, "key") {
                Ok(value) => value,
                Err(error) => return tool_error(error),
            };
            let value = match string_arg(&arguments, "value") {
                Ok(value) => value,
                Err(error) => return tool_error(error),
            };
            with_root(&arguments, |root| {
                preview_change(root, Path::new(&file), &key, &value)
            })
        }
        "apply_change_plan" => apply(&arguments),
        other => tool_error(format!("outil inconnu : {other}")),
    }
}

fn with_root<T, F>(arguments: &Value, action: F) -> Value
where
    T: Serialize,
    F: FnOnce(&Path) -> Result<T, AppError>,
{
    let root = match string_arg(arguments, "root") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    match action(Path::new(&root)) {
        Ok(value) => {
            tool_result(serde_json::to_value(value).unwrap_or_else(|_| json!({ "ok": true })))
        }
        Err(error) => tool_error(error.to_string()),
    }
}

fn find_untranslated(arguments: &Value) -> Value {
    let root = match string_arg(arguments, "root") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let root = Path::new(&root);
    let report = match scan_report(root) {
        Ok(report) => report,
        Err(error) => return tool_error(error.to_string()),
    };
    let context = match open_project(root) {
        Ok(context) => context,
        Err(error) => return tool_error(error.to_string()),
    };
    let target = match requested_locale(arguments, &context.config.target_locales) {
        Ok(locale) => locale,
        Err(error) => return tool_error(error),
    };
    let existing: BTreeSet<&str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == target)
        .map(|resource| resource.key.as_str())
        .collect();
    let source_values: BTreeMap<&str, &str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == context.config.source_locale)
        .map(|resource| (resource.key.as_str(), resource.value.as_str()))
        .collect();

    let mut seen = BTreeSet::new();
    let missing: Vec<Value> = report
        .usages
        .iter()
        .filter(|usage| !existing.contains(usage.key.as_str()))
        .filter(|usage| seen.insert(usage.key.as_str()))
        .map(|usage| {
            json!({
                "key": usage.key,
                "file": usage.file,
                "line": usage.span.line,
                "source_text": source_values.get(usage.key.as_str()).copied().unwrap_or_default(),
            })
        })
        .collect();
    tool_result(json!({
        "locale": target,
        "count": missing.len(),
        "items": missing,
    }))
}

fn translation_context(arguments: &Value) -> Value {
    let root = match string_arg(arguments, "root") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let key = match string_arg(arguments, "key") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let locale = match string_arg(arguments, "locale")
        .and_then(|value| value.parse::<Locale>().map_err(|error| error.to_string()))
    {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let root_path = Path::new(&root);
    let context = match open_project(root_path) {
        Ok(context) => context,
        Err(error) => return tool_error(error.to_string()),
    };
    let report = match scan_report(root_path) {
        Ok(report) => report,
        Err(error) => return tool_error(error.to_string()),
    };
    let glossary = match glossary(root_path) {
        Ok(glossary) => glossary,
        Err(error) => return tool_error(error.to_string()),
    };
    let profile = match load_project_profile(root_path) {
        Ok(profile) => profile,
        Err(error) => return tool_error(error.to_string()),
    };
    let source_value = resource_value(&report.resources, &context.config.source_locale, &key);
    let target_value = resource_value(&report.resources, &locale, &key);
    let usages: Vec<Value> = report
        .usages
        .iter()
        .filter(|usage| usage.key == key)
        .map(|usage| {
            json!({
                "file": usage.file,
                "line": usage.span.line,
                "status": usage.status,
            })
        })
        .collect();
    let terms: Vec<_> = glossary
        .into_iter()
        .filter(|term| term.locale == locale)
        .filter(|term| {
            key.to_lowercase()
                .contains(&term.source_term.to_lowercase())
                || source_value.as_deref().is_some_and(|value| {
                    value
                        .to_lowercase()
                        .contains(&term.source_term.to_lowercase())
                })
        })
        .collect();
    tool_result(json!({
        "key": key,
        "locale": locale,
        "source_locale": context.config.source_locale,
        "source_text": source_value.unwrap_or_default(),
        "target_text": target_value,
        "usages": usages,
        "glossary": terms,
        "profile": {
            "summary": profile.summary,
            "domain": profile.domain,
            "audience": profile.audience,
            "tone": profile.tone,
            "confirmed": profile.confirmed,
        }
    }))
}

fn suggest(arguments: &Value) -> Value {
    let locale = match string_arg(arguments, "locale")
        .and_then(|value| value.parse::<Locale>().map_err(|error| error.to_string()))
    {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let text = match string_arg(arguments, "text") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let key = arguments
        .get("key")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    with_root(arguments, |root| {
        suggest_destination(root, locale.clone(), text.clone(), key.clone())
    })
}

fn apply(arguments: &Value) -> Value {
    if arguments.get("confirm").and_then(Value::as_bool) != Some(true) {
        return tool_error("approbation explicite requise : confirm=true");
    }
    let file = match string_arg(arguments, "file") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let key = match string_arg(arguments, "key") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let value = match string_arg(arguments, "value") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    let hash = match string_arg(arguments, "hash") {
        Ok(value) => value,
        Err(error) => return tool_error(error),
    };
    with_root(arguments, |root| {
        apply_change(root, Path::new(&file), &key, &value, &hash)
    })
}

fn requested_locale(arguments: &Value, targets: &[Locale]) -> Result<Locale, String> {
    match arguments.get("locale").and_then(Value::as_str) {
        Some(value) => value.parse::<Locale>().map_err(|error| error.to_string()),
        None => targets
            .first()
            .cloned()
            .ok_or_else(|| "aucune locale cible configurée".to_string()),
    }
}

fn resource_value(resources: &[ResourceKey], locale: &Locale, key: &str) -> Option<String> {
    resources
        .iter()
        .find(|resource| &resource.locale == locale && resource.key == key)
        .map(|resource| resource.value.clone())
}

fn string_arg(arguments: &Value, name: &str) -> Result<String, String> {
    arguments
        .get(name)
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| format!("argument requis : {name}"))
}

fn tool_result(value: Value) -> Value {
    let structured = if value.is_object() {
        value.clone()
    } else {
        json!({ "result": value })
    };
    json!({
        "content": [{
            "type": "text",
            "text": serde_json::to_string_pretty(&value).unwrap_or_default(),
        }],
        "structuredContent": structured,
        "isError": false,
    })
}

fn tool_error(message: impl Into<String>) -> Value {
    json!({
        "content": [{ "type": "text", "text": message.into() }],
        "isError": true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_initialize_and_lists_tools() {
        let initialize = dispatch(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2024-11-05" }
        }))
        .unwrap();
        assert_eq!(
            initialize["result"]["serverInfo"]["name"],
            "localize-studio"
        );
        assert!(initialize["result"]["capabilities"]["tools"].is_object());

        let list = dispatch(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }))
        .unwrap();
        let tools = list["result"]["tools"].as_array().unwrap();
        assert!(tools.iter().any(|tool| tool["name"] == "validate_project"));
        assert!(tools.iter().any(|tool| tool["name"] == "apply_change_plan"));
    }

    #[test]
    fn apply_requires_confirmation() {
        let result = call_tool(&json!({
            "name": "apply_change_plan",
            "arguments": {
                "root": "/tmp/nope",
                "file": "fr.json",
                "key": "a",
                "value": "b",
                "hash": "h",
                "confirm": false
            }
        }));
        assert_eq!(result["isError"], true);
        assert!(result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("confirm=true"));
    }
}
