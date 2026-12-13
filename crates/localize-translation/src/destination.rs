use std::collections::BTreeMap;

use localize_domain::{DestinationSuggestion, Locale, ResourceKey};

/// Propose un fichier existant pour la locale (le plus utilisé) et une clé
/// dérivée du texte source. Aucun fichier n'est créé.
pub fn suggest_destination(
    resources: &[ResourceKey],
    locale: &Locale,
    existing_key: Option<&str>,
    source_text: &str,
) -> DestinationSuggestion {
    let mut files: BTreeMap<&str, usize> = BTreeMap::new();
    for resource in resources
        .iter()
        .filter(|resource| &resource.locale == locale)
    {
        *files.entry(resource.file.as_str()).or_default() += 1;
    }
    let best = files
        .iter()
        .max_by(|left, right| left.1.cmp(right.1).then_with(|| right.0.cmp(left.0)));

    let (file, reason) = match best {
        Some((file, count)) => (
            (*file).to_string(),
            format!("fichier existant le plus utilisé pour {locale} ({count} clés)"),
        ),
        None => (
            format!("locales/{locale}.json"),
            format!("aucun fichier pour {locale} : convention de repli"),
        ),
    };

    let key = match existing_key {
        Some(key) if !key.trim().is_empty() => key.trim().to_string(),
        _ => format!("common.{}", slug(source_text)),
    };

    DestinationSuggestion { file, key, reason }
}

fn slug(text: &str) -> String {
    let mut slug = String::new();
    let mut previous_dash = false;
    for character in text.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            slug.push(character);
            previous_dash = false;
        } else if !previous_dash && !slug.is_empty() {
            slug.push('-');
            previous_dash = true;
        }
        if slug.chars().count() >= 40 {
            break;
        }
    }
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "string".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource(key: &str, locale: &str, file: &str) -> ResourceKey {
        ResourceKey {
            key: key.into(),
            locale: Locale::parse(locale).unwrap(),
            value: key.into(),
            file: file.into(),
        }
    }

    #[test]
    fn picks_the_most_used_file_and_derives_a_key() {
        let resources = vec![
            resource("home.title", "fr", "locales/fr/common.json"),
            resource("home.subtitle", "fr", "locales/fr/common.json"),
            resource("menu", "fr", "locales/fr/menu.json"),
            resource("home.title", "en", "locales/en/common.json"),
        ];
        let suggestion = suggest_destination(
            &resources,
            &Locale::parse("fr").unwrap(),
            None,
            "Enregistrer les modifications",
        );
        assert_eq!(suggestion.file, "locales/fr/common.json");
        assert_eq!(suggestion.key, "common.enregistrer-les-modifications");
        assert!(suggestion.reason.contains("2 clés"));
    }

    #[test]
    fn falls_back_without_resources() {
        let suggestion = suggest_destination(&[], &Locale::parse("de").unwrap(), None, "Save");
        assert_eq!(suggestion.file, "locales/de.json");
        assert_eq!(suggestion.key, "common.save");
    }

    #[test]
    fn keeps_an_existing_key() {
        let suggestion = suggest_destination(
            &[],
            &Locale::parse("fr").unwrap(),
            Some("home.title"),
            "Welcome",
        );
        assert_eq!(suggestion.key, "home.title");
    }
}
