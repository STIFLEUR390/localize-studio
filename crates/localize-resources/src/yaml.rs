use std::path::Path;

use serde_yaml::Value;

use crate::ResourceError;

/// Lit un fichier YAML de ressources et aplatit les mappings en clés pointées.
pub fn parse_yaml_entries(
    path: &Path,
    content: &str,
) -> Result<Vec<(String, String)>, ResourceError> {
    let value: Value = serde_yaml::from_str(content).map_err(|source| ResourceError::Yaml {
        path: path.to_path_buf(),
        message: source.to_string(),
    })?;
    let mut entries = Vec::new();
    flatten(&value, &mut Vec::new(), &mut entries);
    Ok(entries)
}

fn flatten(value: &Value, prefix: &mut Vec<String>, out: &mut Vec<(String, String)>) {
    match value {
        Value::Mapping(mapping) => {
            for (key, child) in mapping {
                let Some(key) = key.as_str() else {
                    continue;
                };
                prefix.push(key.to_string());
                flatten(child, prefix, out);
                prefix.pop();
            }
        }
        Value::String(text) => {
            if !prefix.is_empty() {
                out.push((prefix.join("."), text.clone()));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_nested_yaml() {
        let source = "home:\n  title: Accueil\n  menu:\n    save: Enregistrer\ncount: 3\n";
        assert_eq!(
            parse_yaml_entries(Path::new("fr.yaml"), source).unwrap(),
            vec![
                ("home.title".to_string(), "Accueil".to_string()),
                ("home.menu.save".to_string(), "Enregistrer".to_string()),
            ]
        );
    }

    #[test]
    fn rejects_invalid_yaml() {
        assert!(parse_yaml_entries(Path::new("bad.yaml"), "a: [").is_err());
    }
}
