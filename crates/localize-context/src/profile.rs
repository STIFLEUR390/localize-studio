use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use localize_domain::{Evidence, ProjectProfile};

use crate::error::ContextError;

pub const PROFILE_PATH: &str = ".localize/profile.json";
const SUMMARY_LIMIT: usize = 280;

/// Charge le profil ; un fichier absent donne un profil vide non confirmé.
pub fn load_profile(root: &Path) -> Result<ProjectProfile, ContextError> {
    let path = root.join(PROFILE_PATH);
    if !path.is_file() {
        return Ok(ProjectProfile::default());
    }
    let bytes = fs::read(&path).map_err(|source| ContextError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| ContextError::Json { path, source })
}

pub fn save_profile(root: &Path, profile: &ProjectProfile) -> Result<(), ContextError> {
    let path = root.join(PROFILE_PATH);
    let mut bytes = serde_json::to_vec_pretty(profile).expect("profil sérialisable");
    bytes.push(b'\n');
    localize_resources::write_atomic_bytes(&path, &bytes, None).map_err(|error| {
        if let localize_resources::ResourceError::Io { path, source } = error {
            ContextError::Io { path, source }
        } else {
            ContextError::Io {
                path: path.clone(),
                source: std::io::Error::other(error.to_string()),
            }
        }
    })
}

/// Construit des hypothèses à partir de README/package.json/Cargo.toml.
///
/// Rien n'est inventé : un champ sans preuve reste vide et `confirmed` reste faux.
pub fn build_profile(root: &Path) -> Result<ProjectProfile, ContextError> {
    let readme = read_optional(root, "README.md")?;
    let package = read_optional(root, "package.json")?;
    let cargo = read_optional(root, "Cargo.toml")?;
    let mut evidence = Vec::new();

    let mut summary = String::new();
    if let Some((source, text)) = &readme {
        if let Some(paragraph) = first_paragraph(text) {
            summary = truncate(&paragraph, SUMMARY_LIMIT);
            evidence.push(Evidence {
                source: source.clone(),
                excerpt: truncate(&paragraph, 200),
            });
        }
    }
    if summary.is_empty() {
        if let Some((source, text)) = &package {
            if let Some(description) = json_description(text) {
                summary = truncate(&description, SUMMARY_LIMIT);
                evidence.push(Evidence {
                    source: source.clone(),
                    excerpt: truncate(&description, 200),
                });
            }
        }
    }
    if summary.is_empty() {
        if let Some((source, text)) = &cargo {
            if let Some(description) = toml_description(text) {
                summary = truncate(&description, SUMMARY_LIMIT);
                evidence.push(Evidence {
                    source: source.clone(),
                    excerpt: truncate(&description, 200),
                });
            }
        }
    }

    let sources: Vec<(&String, &String)> = [&readme, &package, &cargo]
        .into_iter()
        .flatten()
        .map(|(name, text)| (name, text))
        .collect();
    let domain = hypothesis(
        &sources,
        &[
            "localization",
            "localisation",
            "i18n",
            "translation",
            "traduction",
        ],
        "Localisation logicielle",
        &mut evidence,
    );
    let audience = hypothesis(
        &sources,
        &[
            "developer",
            "développeur",
            "devops",
            "engineer",
            "ingénieur",
        ],
        "Développeurs",
        &mut evidence,
    );
    let tone = hypothesis(
        &sources,
        &["technical", "technique", "developer tool", "documentation"],
        "Technique",
        &mut evidence,
    );

    Ok(ProjectProfile {
        summary,
        domain,
        audience,
        tone,
        evidence,
        confirmed: false,
        updated_at: now_ms(),
    })
}

fn hypothesis(
    sources: &[(&String, &String)],
    keywords: &[&str],
    label: &str,
    evidence: &mut Vec<Evidence>,
) -> String {
    for (source, text) in sources {
        let lower = text.to_lowercase();
        if keywords.iter().any(|keyword| lower.contains(keyword)) {
            evidence.push(Evidence {
                source: (*source).clone(),
                excerpt: truncate(text, 160),
            });
            return label.to_string();
        }
    }
    String::new()
}

fn read_optional(root: &Path, name: &str) -> Result<Option<(String, String)>, ContextError> {
    let path = root.join(name);
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|source| ContextError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(Some((name.to_string(), text)))
}

fn first_paragraph(text: &str) -> Option<String> {
    let mut lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !lines.is_empty() {
                break;
            }
            continue;
        }
        if trimmed.starts_with('#')
            || trimmed.starts_with('>')
            || trimmed.starts_with('!')
            || trimmed.starts_with("```")
        {
            if !lines.is_empty() {
                break;
            }
            continue;
        }
        lines.push(trimmed);
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join(" "))
    }
}

fn json_description(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let description = value.get("description")?.as_str()?.trim();
    if description.is_empty() {
        None
    } else {
        Some(description.to_string())
    }
}

fn toml_description(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim();
        let value = line.strip_prefix("description")?.trim_start();
        let value = value.strip_prefix('=')?.trim();
        let value = value.trim_matches('"');
        if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        }
    })
}

fn truncate(value: &str, limit: usize) -> String {
    let mut truncated: String = value.chars().take(limit).collect();
    if value.chars().count() > limit {
        truncated.push('…');
    }
    truncated
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_profile_from_evidence() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("README.md"),
            "# Localize Studio\n\nA localization tool for developers with technical documentation.\n",
        )
        .unwrap();
        let profile = build_profile(dir.path()).unwrap();
        assert!(profile.summary.contains("localization"));
        assert_eq!(profile.domain, "Localisation logicielle");
        assert_eq!(profile.audience, "Développeurs");
        assert_eq!(profile.tone, "Technique");
        assert!(!profile.evidence.is_empty());
        assert!(!profile.confirmed);
    }

    #[test]
    fn does_not_invent_fields_without_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let profile = build_profile(dir.path()).unwrap();
        assert!(profile.summary.is_empty());
        assert!(profile.domain.is_empty());
        assert!(profile.audience.is_empty());
        assert!(profile.evidence.is_empty());
    }

    #[test]
    fn saves_and_loads_the_profile() {
        let dir = tempfile::tempdir().unwrap();
        let mut profile = build_profile(dir.path()).unwrap();
        profile.summary = "Résumé manuel".into();
        profile.confirmed = true;
        save_profile(dir.path(), &profile).unwrap();
        assert_eq!(load_profile(dir.path()).unwrap(), profile);
    }
}
