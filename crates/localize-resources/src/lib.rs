//! Adaptateur JSON pour les fichiers de ressources de traduction.
//!
//! Les objets imbriqués sont exposés en clés pointées (`home.title`). L'ordre du
//! document est conservé pour éviter les diffs parasites lors d'une écriture.

mod php;
mod po;
mod yaml;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub use php::parse_php_entries;
pub use po::parse_po_entries;
pub use yaml::parse_yaml_entries;

#[derive(Debug, Error)]
pub enum ResourceError {
    #[error("lecture impossible pour {path} : {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("JSON invalide dans {path} : {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("la racine de {path} doit être un objet JSON")]
    InvalidRoot { path: PathBuf },
    #[error("fichier PHP de ressources invalide {path} : {message}")]
    Php { path: PathBuf, message: String },
    #[error("YAML invalide dans {path} : {message}")]
    Yaml { path: PathBuf, message: String },
    #[error("PO invalide dans {path} : {message}")]
    Po { path: PathBuf, message: String },
    #[error("clé invalide : {key}")]
    InvalidKey { key: String },
    #[error("le fichier {path} a changé depuis la lecture (attendu {expected}, trouvé {actual})")]
    StaleFile {
        path: PathBuf,
        expected: String,
        actual: String,
    },
}

/// Document de ressources JSON, ordre et valeurs non textuelles préservés.
#[derive(Debug, Clone)]
pub struct ResourceDocument {
    path: PathBuf,
    value: Value,
}

impl ResourceDocument {
    pub fn parse(path: &Path, content: &str) -> Result<Self, ResourceError> {
        let value: Value = serde_json::from_str(content).map_err(|source| ResourceError::Json {
            path: path.to_path_buf(),
            source,
        })?;
        if !value.is_object() {
            return Err(ResourceError::InvalidRoot {
                path: path.to_path_buf(),
            });
        }
        Ok(Self {
            path: path.to_path_buf(),
            value,
        })
    }

    /// Lit le fichier et retourne aussi le hash des octets lus.
    pub fn from_file(path: &Path) -> Result<(Self, String), ResourceError> {
        let bytes = fs::read(path).map_err(|source| ResourceError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let content = String::from_utf8_lossy(&bytes);
        let hash = hash_bytes(&bytes);
        Ok((Self::parse(path, &content)?, hash))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Toutes les feuilles textuelles, en ordre de document.
    pub fn entries(&self) -> Vec<(String, String)> {
        let mut entries = Vec::new();
        let mut prefix = Vec::new();
        flatten(&self.value, &mut prefix, &mut entries);
        entries
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        let mut current = &self.value;
        for part in key.split('.') {
            current = current.as_object()?.get(part)?;
        }
        current.as_str()
    }

    /// Ajoute ou remplace une valeur textuelle, en créant les objets manquants.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), ResourceError> {
        let parts: Vec<&str> = key.split('.').collect();
        if key.is_empty() || parts.iter().any(|part| part.is_empty()) {
            return Err(ResourceError::InvalidKey {
                key: key.to_string(),
            });
        }
        let mut current = self
            .value
            .as_object_mut()
            .expect("la racine est validée à la construction");
        for part in &parts[..parts.len() - 1] {
            current = current
                .entry((*part).to_string())
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .ok_or_else(|| ResourceError::InvalidKey {
                    key: key.to_string(),
                })?;
        }
        current.insert(
            parts[parts.len() - 1].to_string(),
            Value::String(value.into()),
        );
        Ok(())
    }

    pub fn to_json(&self) -> String {
        let mut rendered = serde_json::to_string_pretty(&self.value)
            .expect("une Value JSON est toujours sérialisable");
        rendered.push('\n');
        rendered
    }

    /// Écrit atomiquement. `expected_hash` protège contre une modification concurrente.
    pub fn write_atomic(&self, expected_hash: Option<&str>) -> Result<(), ResourceError> {
        write_atomic_bytes(&self.path, self.to_json().as_bytes(), expected_hash)
    }
}

fn flatten(value: &Value, prefix: &mut Vec<String>, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                prefix.push(key.clone());
                flatten(child, prefix, out);
                prefix.pop();
            }
        }
        Value::String(text) if !prefix.is_empty() => {
            out.push((prefix.join("."), text.clone()));
        }
        _ => {}
    }
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn hash_file(path: &Path) -> Result<String, ResourceError> {
    let bytes = fs::read(path).map_err(|source| ResourceError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(hash_bytes(&bytes))
}

pub fn write_atomic_bytes(
    path: &Path,
    bytes: &[u8],
    expected_hash: Option<&str>,
) -> Result<(), ResourceError> {
    if let Some(expected) = expected_hash {
        let actual = match fs::read(path) {
            Ok(existing) => hash_bytes(&existing),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => "absent".to_string(),
            Err(source) => {
                return Err(ResourceError::Io {
                    path: path.to_path_buf(),
                    source,
                })
            }
        };
        if actual != expected {
            return Err(ResourceError::StaleFile {
                path: path.to_path_buf(),
                expected: expected.to_string(),
                actual,
            });
        }
    }
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| ResourceError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes).map_err(|source| ResourceError::Io {
        path: tmp.clone(),
        source,
    })?;
    fs::rename(&tmp, path).map_err(|source| ResourceError::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(content: &str) -> ResourceDocument {
        ResourceDocument::parse(Path::new("fr.json"), content).unwrap()
    }

    #[test]
    fn flattens_nested_objects_in_order() {
        let doc = document(r#"{"home":{"title":"Accueil","cta":"Go"},"menu":"Menu"}"#);
        assert_eq!(
            doc.entries(),
            vec![
                ("home.title".to_string(), "Accueil".to_string()),
                ("home.cta".to_string(), "Go".to_string()),
                ("menu".to_string(), "Menu".to_string()),
            ]
        );
        assert_eq!(doc.get("home.title"), Some("Accueil"));
    }

    #[test]
    fn sets_existing_and_new_nested_keys() {
        let mut doc = document(r#"{"home":{"title":"Accueil","count":3}}"#);
        doc.set("home.title", "Bienvenue").unwrap();
        doc.set("home.subtitle", "Sous-titre").unwrap();
        assert_eq!(doc.get("home.title"), Some("Bienvenue"));
        assert_eq!(doc.get("home.subtitle"), Some("Sous-titre"));
        assert!(doc.to_json().contains("\"count\": 3"));
    }

    #[test]
    fn rejects_invalid_documents_and_keys() {
        let err = ResourceDocument::parse(Path::new("bad.json"), "[]");
        assert!(matches!(err, Err(ResourceError::InvalidRoot { .. })));
        let mut doc = document(r#"{"a":"b"}"#);
        assert!(doc.set("a.b", "x").is_err());
        assert!(doc.set("..", "x").is_err());
    }

    #[test]
    fn round_trip_and_atomic_write_detects_stale_hash() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fr.json");
        fs::write(&path, "{\"a\":\"b\"}\n").unwrap();
        let (mut doc, hash) = ResourceDocument::from_file(&path).unwrap();
        doc.set("a", "c").unwrap();
        doc.write_atomic(Some(&hash)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\n  \"a\": \"c\"\n}\n");

        let stale = doc.write_atomic(Some(&hash));
        assert!(matches!(stale, Err(ResourceError::StaleFile { .. })));
    }
}
