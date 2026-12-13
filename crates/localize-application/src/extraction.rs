use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use localize_domain::{
    CandidateKind, CoverageStats, ExtractionReport, FileLanguage, Locale, LocaleCoverage,
    ProjectConfig, ResolvedUsage, ResourceKey, UsageStatus,
};
use localize_extractors::{extract_file, ExtractionOutput};
use localize_resources::{
    parse_php_entries, parse_po_entries, parse_yaml_entries, ResourceDocument,
};
use localize_storage::Database;

use crate::error::AppError;
use crate::project::{open_project, ProjectContext};
use crate::time::now_ms;

/// Analyse complète des sources et ressources du projet.
///
/// shortcut: tout est réextrait à chaque index ; passer à une extraction
/// incrémentale par fichier quand les gros dépôts le justifieront.
pub(crate) fn analyze_project(
    context: &ProjectContext,
    inventory: &localize_domain::InventoryReport,
) -> Result<ExtractionReport, AppError> {
    let config = &context.config;
    let locales = all_locales(config);
    let mut candidates = Vec::new();
    let mut usages = Vec::new();
    let mut resources = Vec::new();
    let mut errors = Vec::new();
    let mut files_analyzed = 0u64;
    let mut files_skipped = 0u64;

    for entry in inventory.included() {
        let language = FileLanguage::from_path(Path::new(&entry.path));
        match language {
            FileLanguage::TypeScript
            | FileLanguage::JavaScript
            | FileLanguage::Vue
            | FileLanguage::Php
            | FileLanguage::Rust
            | FileLanguage::Go
            | FileLanguage::Dart
            | FileLanguage::Svelte
            | FileLanguage::Astro => {
                if language == FileLanguage::Php && is_php_resource(&entry.path) {
                    files_analyzed += 1;
                    let Some(locale) = detect_locale(&entry.path, &locales) else {
                        errors.push(format!(
                            "{} : locale introuvable pour une ressource PHP",
                            entry.path
                        ));
                        continue;
                    };
                    match parse_php_entries(
                        &context.root.join(&entry.path),
                        &fs::read_to_string(context.root.join(&entry.path)).unwrap_or_default(),
                    ) {
                        Ok(entries) => {
                            let prefix = Path::new(&entry.path)
                                .file_stem()
                                .and_then(|stem| stem.to_str())
                                .unwrap_or_default()
                                .to_string();
                            for (key, value) in entries {
                                resources.push(ResourceKey {
                                    key: if prefix.is_empty() {
                                        key
                                    } else {
                                        format!("{prefix}.{key}")
                                    },
                                    locale: locale.clone(),
                                    value,
                                    file: entry.path.clone(),
                                });
                            }
                        }
                        Err(error) => errors.push(error.to_string()),
                    }
                    continue;
                }
                files_analyzed += 1;
                match extract_file(&context.root, &entry.path, language) {
                    Ok(output) => merge(&mut candidates, &mut usages, output),
                    Err(error) => errors.push(error.to_string()),
                }
            }
            FileLanguage::Yaml => match detect_locale(&entry.path, &locales) {
                Some(locale) => {
                    files_analyzed += 1;
                    let content =
                        fs::read_to_string(context.root.join(&entry.path)).unwrap_or_default();
                    match parse_yaml_entries(&context.root.join(&entry.path), &content) {
                        Ok(entries) => {
                            for (key, value) in entries {
                                resources.push(ResourceKey {
                                    key,
                                    locale: locale.clone(),
                                    value,
                                    file: entry.path.clone(),
                                });
                            }
                        }
                        Err(error) => errors.push(error.to_string()),
                    }
                }
                None => files_skipped += 1,
            },
            FileLanguage::Po => {
                let pot = entry.path.ends_with(".pot");
                let locale = if pot {
                    Some(config.source_locale.clone())
                } else {
                    detect_locale(&entry.path, &locales)
                };
                match locale {
                    Some(locale) => {
                        files_analyzed += 1;
                        let content =
                            fs::read_to_string(context.root.join(&entry.path)).unwrap_or_default();
                        match parse_po_entries(&context.root.join(&entry.path), &content) {
                            Ok(entries) => {
                                for (key, value) in entries {
                                    let value = if pot && value.trim().is_empty() {
                                        key.clone()
                                    } else {
                                        value
                                    };
                                    resources.push(ResourceKey {
                                        key,
                                        locale: locale.clone(),
                                        value,
                                        file: entry.path.clone(),
                                    });
                                }
                            }
                            Err(error) => errors.push(error.to_string()),
                        }
                    }
                    None => files_skipped += 1,
                }
            }
            FileLanguage::Json | FileLanguage::Arb => match detect_locale(&entry.path, &locales) {
                Some(locale) => {
                    files_analyzed += 1;
                    match ResourceDocument::from_file(&context.root.join(&entry.path)) {
                        Ok((document, _hash)) => {
                            for (key, value) in document.entries() {
                                if language == FileLanguage::Arb && key.starts_with('@') {
                                    continue;
                                }
                                resources.push(ResourceKey {
                                    key,
                                    locale: locale.clone(),
                                    value,
                                    file: entry.path.clone(),
                                });
                            }
                        }
                        Err(error) => errors.push(error.to_string()),
                    }
                }
                None => files_skipped += 1,
            },
            _ => files_skipped += 1,
        }
    }

    let source_keys: BTreeSet<String> = resources
        .iter()
        .filter(|resource| resource.locale == config.source_locale)
        .map(|resource| resource.key.clone())
        .collect();
    let mut used = BTreeSet::new();
    let mut resolved = 0u64;
    let mut missing = 0u64;
    let mut resolved_usages = Vec::with_capacity(usages.len());
    for usage in usages {
        used.insert(usage.key.clone());
        let status = if source_keys.contains(&usage.key) {
            resolved += 1;
            UsageStatus::Resolved
        } else {
            missing += 1;
            UsageStatus::Missing
        };
        resolved_usages.push(ResolvedUsage {
            key: usage.key,
            call: usage.call,
            file: usage.file,
            span: usage.span,
            status,
        });
    }
    let orphan_keys = source_keys
        .iter()
        .filter(|key| !used.contains(*key))
        .count();
    let hardcoded = candidates
        .iter()
        .filter(|candidate| candidate.kind == CandidateKind::HardcodedText)
        .count() as u64;
    let i18n_calls = candidates
        .iter()
        .filter(|candidate| candidate.kind == CandidateKind::I18nCall)
        .count() as u64;
    let coverage = CoverageStats {
        files_analyzed,
        files_skipped,
        hardcoded,
        i18n_calls,
        resolved_usages: resolved,
        missing_usages: missing,
        keys_used: used.len() as u64,
        orphan_keys: orphan_keys as u64,
        resource_keys: resources.len() as u64,
        locales: locales
            .iter()
            .map(|locale| LocaleCoverage {
                locale: locale.clone(),
                keys: resources
                    .iter()
                    .filter(|resource| &resource.locale == locale)
                    .count() as u64,
            })
            .collect(),
    };

    Ok(ExtractionReport {
        generated_at: now_ms(),
        candidates,
        usages: resolved_usages,
        resources,
        coverage,
        errors,
    })
}

fn is_php_resource(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    (normalized.starts_with("lang/") || normalized.contains("/lang/"))
        && normalized.ends_with(".php")
        && !normalized.ends_with(".blade.php")
}

fn all_locales(config: &ProjectConfig) -> Vec<Locale> {
    let mut locales = vec![config.source_locale.clone()];
    locales.extend(config.target_locales.iter().cloned());
    locales
}

/// Trouve une locale configurée dans le chemin (`locales/fr.json`,
/// `lang/fr/common.json`, `messages.fr.json`).
pub(crate) fn detect_locale(path: &str, locales: &[Locale]) -> Option<Locale> {
    let components: Vec<&str> = path.split('/').collect();
    for locale in locales {
        let code = locale.as_str().to_ascii_lowercase();
        let matches = components.iter().any(|component| {
            let lower = component.to_ascii_lowercase();
            let stem = lower.split('.').next().unwrap_or_default();
            stem == code
                || lower == format!("{code}.json")
                || lower.ends_with(&format!(".{code}.json"))
                || stem.ends_with(&format!("_{code}"))
                || stem.ends_with(&format!("-{code}"))
        });
        if matches {
            return Some(locale.clone());
        }
    }
    None
}

fn merge(
    candidates: &mut Vec<localize_domain::StringCandidate>,
    usages: &mut Vec<localize_domain::KeyUsage>,
    output: ExtractionOutput,
) {
    candidates.extend(output.candidates);
    usages.extend(output.usages);
}

/// Dernière analyse persistée, sans réindexer.
pub fn scan_report(root: &Path) -> Result<ExtractionReport, AppError> {
    let context = open_project(root)?;
    let database = Database::open(&ProjectConfig::index_path(&context.root))?;
    database
        .extraction_runs()
        .last(&context.project.id)?
        .ok_or(AppError::NoExtraction)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indexing::{run_index, RunIndexOptions};
    use crate::project::{init_project, InitOptions};
    use localize_domain::UsageStatus;
    use std::fs;

    fn write(root: &Path, rel: &str, contents: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    #[test]
    fn detects_locales_from_common_layouts() {
        let locales = vec![
            Locale::parse("en").unwrap(),
            Locale::parse("fr").unwrap(),
            Locale::parse("pt-BR").unwrap(),
        ];
        assert_eq!(
            detect_locale("locales/fr/common.json", &locales),
            Some(Locale::parse("fr").unwrap())
        );
        assert_eq!(
            detect_locale("lang/en.json", &locales),
            Some(Locale::parse("en").unwrap())
        );
        assert_eq!(
            detect_locale("src/i18n/messages.pt-BR.json", &locales),
            Some(Locale::parse("pt-BR").unwrap())
        );
        assert_eq!(detect_locale("package.json", &locales), None);
    }

    #[test]
    fn resolves_keys_and_computes_coverage() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(
            dir.path(),
            "locales/en.json",
            r#"{"home":{"title":"Home"},"unused":"Unused"}"#,
        );
        write(
            dir.path(),
            "locales/fr.json",
            r#"{"home":{"title":"Accueil"}}"#,
        );
        write(
            dir.path(),
            "src/app.ts",
            "const a = t('home.title');\nconst b = t('missing.key');\nconst label = \"Hello world\";\n",
        );
        write(
            dir.path(),
            "src/App.vue",
            "<template>\n  <p>Bonjour</p>\n  <h1>{{ $t('home.title') }}</h1>\n</template>\n",
        );

        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let report = scan_report(dir.path()).unwrap();

        assert!(report.errors.is_empty());
        assert!(report
            .usages
            .iter()
            .any(|usage| usage.key == "home.title" && usage.status == UsageStatus::Resolved));
        assert!(report
            .usages
            .iter()
            .any(|usage| usage.key == "missing.key" && usage.status == UsageStatus::Missing));
        assert_eq!(report.coverage.resource_keys, 3);
        assert_eq!(report.coverage.orphan_keys, 1);
        assert_eq!(report.coverage.missing_usages, 1);
        assert!(report.coverage.hardcoded >= 2);
        assert_eq!(report.coverage.locales.len(), 2);
        assert_eq!(report.coverage.locales[0].keys, 2);
        assert_eq!(report.coverage.locales[1].keys, 1);
        assert!(report
            .candidates
            .iter()
            .any(|candidate| candidate.text == "Bonjour"));
    }

    #[test]
    fn resolves_svelte_and_astro_usages() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(
            dir.path(),
            "locales/en.json",
            r#"{"home":{"title":"Home"},"footer":{"legal":"Legal"}}"#,
        );
        write(
            dir.path(),
            "locales/fr.json",
            r#"{"home":{"title":"Accueil"},"footer":{"legal":"Mentions"}}"#,
        );
        write(
            dir.path(),
            "src/App.svelte",
            "<script>const title = t('home.title');</script>\n<h1>{$t('home.title')}</h1>\n",
        );
        write(
            dir.path(),
            "src/pages/index.astro",
            "---\nconst t = () => ''; t('footer.legal');\n---\n<p>{$t('footer.legal')}</p>\n",
        );

        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let report = scan_report(dir.path()).unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert!(report
            .usages
            .iter()
            .any(|usage| { usage.key == "home.title" && usage.status == UsageStatus::Resolved }));
        assert!(report
            .usages
            .iter()
            .any(|usage| { usage.key == "footer.legal" && usage.status == UsageStatus::Resolved }));
    }

    #[test]
    fn resolves_flutter_arb_resources() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(
            dir.path(),
            "lib/l10n/app_en.arb",
            r#"{"@@locale":"en","title":"Welcome","save":"Save"}"#,
        );
        write(
            dir.path(),
            "lib/l10n/app_fr.arb",
            r#"{"@@locale":"fr","title":"Bienvenue","save":"Enregistrer"}"#,
        );
        write(
            dir.path(),
            "lib/main.dart",
            "Text(AppLocalizations.of(context)!.title);\nText(context.l10n.save);\n",
        );

        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let report = scan_report(dir.path()).unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert!(report.resources.iter().any(|resource| {
            resource.key == "title"
                && resource.locale.as_str() == "fr"
                && resource.value == "Bienvenue"
        }));
        assert!(!report
            .resources
            .iter()
            .any(|resource| resource.key.starts_with('@')));
        assert!(report
            .usages
            .iter()
            .any(|usage| usage.key == "title" && usage.status == UsageStatus::Resolved));
        assert!(report
            .usages
            .iter()
            .any(|usage| usage.key == "save" && usage.status == UsageStatus::Resolved));
    }

    #[test]
    fn resolves_rust_and_go_usages() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(
            dir.path(),
            "locales/en.json",
            r#"{"home":{"title":"Home"},"actions":{"save":"Save"}}"#,
        );
        write(
            dir.path(),
            "locales/fr.json",
            r#"{"home":{"title":"Accueil"},"actions":{"save":"Enregistrer"}}"#,
        );
        write(dir.path(), "src/main.rs", "let title = t!(\"home.title\");");
        write(dir.path(), "main.go", "i18n.T(\"actions.save\")");

        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let report = scan_report(dir.path()).unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(report.coverage.locales.len(), 2);
        assert!(report
            .usages
            .iter()
            .any(|usage| { usage.key == "home.title" && usage.status == UsageStatus::Resolved }));
        assert!(report
            .usages
            .iter()
            .any(|usage| { usage.key == "actions.save" && usage.status == UsageStatus::Resolved }));
    }

    #[test]
    fn resolves_yaml_and_po_resources() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(
            dir.path(),
            "locales/en.yaml",
            "home:\n  title: Home\n  save: Save\n",
        );
        write(dir.path(), "locales/fr.yaml", "home:\n  title: Accueil\n");
        write(
            dir.path(),
            "locales/en.po",
            "msgid \"Hello\"\nmsgstr \"Hello\"\n",
        );
        write(
            dir.path(),
            "locales/fr.po",
            "msgid \"Hello\"\nmsgstr \"Bonjour\"\n",
        );
        write(
            dir.path(),
            "src/app.ts",
            "t('home.title'); t('home.save');\n",
        );
        write(dir.path(), "src/legacy.php", "<?php gettext('Hello');\n");

        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let report = scan_report(dir.path()).unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert!(report
            .resources
            .iter()
            .any(|resource| { resource.key == "home.title" && resource.locale.as_str() == "fr" }));
        assert!(report.resources.iter().any(|resource| {
            resource.key == "Hello"
                && resource.locale.as_str() == "fr"
                && resource.value == "Bonjour"
        }));
        assert!(report
            .usages
            .iter()
            .any(|usage| usage.key == "home.title" && usage.status == UsageStatus::Resolved));
        assert!(report
            .usages
            .iter()
            .any(|usage| usage.key == "Hello" && usage.status == UsageStatus::Resolved));
    }

    #[test]
    fn resolves_laravel_php_resources() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        write(
            dir.path(),
            "lang/en/messages.php",
            "<?php return ['welcome' => 'Welcome', 'nested' => ['title' => 'Title']];",
        );
        write(
            dir.path(),
            "lang/fr/messages.php",
            "<?php return ['welcome' => 'Bienvenue', 'nested' => ['title' => 'Titre']];",
        );
        write(
            dir.path(),
            "app/Http/HomeController.php",
            "<?php echo __('messages.welcome'); echo __('messages.nested.title');",
        );

        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        let report = scan_report(dir.path()).unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert!(report.resources.iter().any(|resource| {
            resource.key == "messages.welcome" && resource.locale.as_str() == "en"
        }));
        assert!(report
            .resources
            .iter()
            .any(|resource| resource.key == "messages.nested.title"));
        assert!(report.usages.iter().any(|usage| {
            usage.key == "messages.welcome" && usage.status == UsageStatus::Resolved
        }));
    }

    #[test]
    fn scan_before_index_is_explicit() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        assert!(matches!(
            scan_report(dir.path()),
            Err(AppError::NoExtraction)
        ));
    }
}
