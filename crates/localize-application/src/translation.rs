use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use localize_domain::{
    BatchResult, DestinationSuggestion, GlossaryTerm, Locale, ProjectProfile, PromptPreview,
    TranslationRequest, TranslationSuggestion,
};
use localize_providers::{HttpProvider, Provider, ProviderError};
use localize_translation::{build_prompt, validate_suggestion};

use crate::error::AppError;
use crate::extraction::scan_report;
use crate::project::open_project;
use crate::providers::find_provider;
use crate::time::now_ms;

/// Construit le prompt sans aucun appel réseau.
pub fn translation_prompt(
    root: &Path,
    target: Locale,
    key: String,
    text: String,
    context: String,
) -> Result<PromptPreview, AppError> {
    let project = open_project(root)?;
    let profile = localize_context::load_profile(&project.root)?;
    let glossary = localize_context::load_glossary(&project.root)?;
    let request = TranslationRequest {
        key,
        source_locale: project.config.source_locale.clone(),
        target_locale: target,
        source_text: text,
        context,
    };
    Ok(build_prompt(&profile, &glossary, &request))
}

pub fn translate_string(
    root: &Path,
    provider_id: &str,
    target: Locale,
    key: String,
    text: String,
    context: String,
) -> Result<TranslationSuggestion, AppError> {
    let config = find_provider(root, provider_id)?;
    let provider = HttpProvider::new(config)?;
    translate_with_provider(root, &provider, target, key, text, context)
}

pub(crate) fn translate_with_provider<P: Provider + ?Sized>(
    root: &Path,
    provider: &P,
    target: Locale,
    key: String,
    text: String,
    context: String,
) -> Result<TranslationSuggestion, AppError> {
    let project = open_project(root)?;
    let profile = localize_context::load_profile(&project.root)?;
    let glossary = localize_context::load_glossary(&project.root)?;
    let request = TranslationRequest {
        key,
        source_locale: project.config.source_locale.clone(),
        target_locale: target,
        source_text: text,
        context,
    };
    Ok(complete_and_validate(
        provider, &profile, &glossary, &request,
    )?)
}

pub fn translate_batch(
    root: &Path,
    provider_id: &str,
    target: Locale,
    limit: Option<usize>,
) -> Result<BatchResult, AppError> {
    let config = find_provider(root, provider_id)?;
    let provider = HttpProvider::new(config)?;
    translate_batch_with(root, &provider, target, limit)
}

/// Propose fichier et clé sans créer ni modifier de ressource.
pub fn suggest_destination(
    root: &Path,
    target: Locale,
    source_text: String,
    existing_key: Option<String>,
) -> Result<DestinationSuggestion, AppError> {
    let report = scan_report(root)?;
    Ok(localize_translation::suggest_destination(
        &report.resources,
        &target,
        existing_key.as_deref(),
        &source_text,
    ))
}

pub(crate) fn translate_batch_with<P: Provider + ?Sized>(
    root: &Path,
    provider: &P,
    target: Locale,
    limit: Option<usize>,
) -> Result<BatchResult, AppError> {
    let project = open_project(root)?;
    let report = scan_report(&project.root)?;
    let profile = localize_context::load_profile(&project.root)?;
    let glossary = localize_context::load_glossary(&project.root)?;

    let target_keys: BTreeSet<&str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == target)
        .map(|resource| resource.key.as_str())
        .collect();
    let source_values: BTreeMap<&str, &str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == project.config.source_locale)
        .map(|resource| (resource.key.as_str(), resource.value.as_str()))
        .collect();

    let mut seen = BTreeSet::new();
    let mut pending = Vec::new();
    for usage in &report.usages {
        if !seen.insert(usage.key.as_str()) || target_keys.contains(usage.key.as_str()) {
            continue;
        }
        pending.push(usage.key.clone());
    }

    let max = provider
        .config()
        .max_batch_items
        .min(limit.unwrap_or(usize::MAX));
    let total = pending.len();
    let mut suggestions = Vec::new();
    let mut errors = Vec::new();
    let mut attempted = 0usize;
    for key in pending.into_iter().take(max) {
        attempted += 1;
        let Some(text) = source_values.get(key.as_str()) else {
            errors.push(format!("{key} : texte source introuvable"));
            continue;
        };
        let request = TranslationRequest {
            key: key.clone(),
            source_locale: project.config.source_locale.clone(),
            target_locale: target.clone(),
            source_text: (*text).to_string(),
            context: String::new(),
        };
        match complete_and_validate(provider, &profile, &glossary, &request) {
            Ok(suggestion) => suggestions.push(suggestion),
            Err(error) => errors.push(format!("{key} : {error}")),
        }
    }

    Ok(BatchResult {
        provider_id: provider.config().id.clone(),
        locale: target,
        suggestions,
        errors,
        skipped: total.saturating_sub(attempted),
    })
}

pub(crate) fn complete_and_validate<P: Provider + ?Sized>(
    provider: &P,
    profile: &ProjectProfile,
    glossary: &[GlossaryTerm],
    request: &TranslationRequest,
) -> Result<TranslationSuggestion, ProviderError> {
    let config = provider.config();
    let prompt = build_prompt(profile, glossary, request);
    let raw = provider.complete(&prompt.system, &prompt.user)?;
    let suggestion = strip_wrapping_quotes(raw.trim());
    let issues = validate_suggestion(request, &suggestion, glossary);
    Ok(TranslationSuggestion {
        key: request.key.clone(),
        locale: request.target_locale.clone(),
        source_text: request.source_text.clone(),
        suggestion,
        provider_id: config.id.clone(),
        provider_name: config.name.clone(),
        model: config.model.clone(),
        prompt,
        valid: issues.is_empty(),
        issues,
        created_at: now_ms(),
    })
}

fn strip_wrapping_quotes(value: &str) -> String {
    let bytes = value.as_bytes();
    if bytes.len() >= 2 {
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            return value[1..value.len() - 1].trim().to_string();
        }
    }
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indexing::{run_index, RunIndexOptions};
    use crate::project::{init_project, InitOptions};
    use localize_domain::{ProviderConfig, ProviderTest};
    use std::cell::Cell;
    use std::fs;

    struct FakeProvider {
        config: ProviderConfig,
        reply: String,
        calls: Cell<usize>,
    }

    impl FakeProvider {
        fn new(reply: &str) -> Self {
            Self {
                config: ProviderConfig {
                    id: "fake".into(),
                    name: "Fake".into(),
                    endpoint: "http://127.0.0.1:1/v1".into(),
                    model: "fake-model".into(),
                    api_key_env: "UNUSED".into(),
                    timeout_ms: 1_000,
                    max_input_chars: 4_000,
                    max_batch_items: 5,
                    enabled: true,
                },
                reply: reply.into(),
                calls: Cell::new(0),
            }
        }
    }

    impl Provider for FakeProvider {
        fn config(&self) -> &ProviderConfig {
            &self.config
        }

        fn test(&self) -> Result<ProviderTest, ProviderError> {
            Ok(ProviderTest {
                ok: true,
                latency_ms: 1,
                provider_id: self.config.id.clone(),
                model: self.config.model.clone(),
                message: "ok".into(),
            })
        }

        fn complete(&self, _system: &str, _user: &str) -> Result<String, ProviderError> {
            self.calls.set(self.calls.get() + 1);
            Ok(self.reply.clone())
        }
    }

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        fs::create_dir_all(dir.path().join("locales")).unwrap();
        fs::create_dir_all(dir.path().join("src")).unwrap();
        fs::write(
            dir.path().join("locales/en.json"),
            r#"{"home":{"title":"Home {name}","subtitle":"Dashboard"},"actions":{"save":"Save"}}"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("src/app.ts"),
            "t('home.title'); t('home.subtitle'); t('actions.save');\n",
        )
        .unwrap();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        dir
    }

    #[test]
    fn translates_one_string_and_flags_placeholder_issues() {
        let dir = project();
        let provider = FakeProvider::new("\"Accueil {name}\"");
        let suggestion = translate_with_provider(
            dir.path(),
            &provider,
            Locale::parse("fr").unwrap(),
            "home.title".into(),
            "Home {name}".into(),
            "Header".into(),
        )
        .unwrap();
        assert_eq!(suggestion.suggestion, "Accueil {name}");
        assert!(suggestion.valid);
        assert_eq!(suggestion.provider_name, "Fake");

        let broken = FakeProvider::new("Accueil");
        let suggestion = translate_with_provider(
            dir.path(),
            &broken,
            Locale::parse("fr").unwrap(),
            "home.title".into(),
            "Home {name}".into(),
            String::new(),
        )
        .unwrap();
        assert!(!suggestion.valid);
        assert!(suggestion
            .issues
            .iter()
            .any(|issue| issue.contains("manquant")));
    }

    #[test]
    fn batches_missing_keys_and_respects_the_limit() {
        let dir = project();
        let provider = FakeProvider::new("Traduction");
        let result =
            translate_batch_with(dir.path(), &provider, Locale::parse("fr").unwrap(), None)
                .unwrap();
        assert_eq!(result.suggestions.len(), 3);
        assert_eq!(result.skipped, 0);
        assert_eq!(provider.calls.get(), 3);

        let limited =
            translate_batch_with(dir.path(), &provider, Locale::parse("fr").unwrap(), Some(1))
                .unwrap();
        assert_eq!(limited.suggestions.len(), 1);
        assert_eq!(limited.skipped, 2);
    }

    #[test]
    fn builds_a_prompt_without_calling_the_provider() {
        let dir = project();
        let prompt = translation_prompt(
            dir.path(),
            Locale::parse("fr").unwrap(),
            "home.title".into(),
            "Home {name}".into(),
            "Header".into(),
        )
        .unwrap();
        assert!(prompt.system.contains("Target locale: fr"));
        assert!(prompt.user.contains("home.title"));
    }
}
