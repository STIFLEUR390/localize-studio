use std::collections::BTreeSet;
use std::path::Path;

use localize_domain::{
    JobItem, JobItemStatus, JobStatus, Locale, ProjectConfig, TranslationJob, TranslationRequest,
};
use localize_providers::{HttpProvider, Provider};
use localize_storage::Database;

use crate::error::AppError;
use crate::extraction::scan_report;
use crate::project::open_project;
use crate::providers::find_provider;
use crate::time::now_ms;
use crate::translation::complete_and_validate;

pub fn start_batch(
    root: &Path,
    provider_id: &str,
    target: Locale,
    limit: Option<usize>,
) -> Result<TranslationJob, AppError> {
    let context = open_project(root)?;
    let report = scan_report(&context.root)?;
    let provider = find_provider(root, provider_id)?;

    let target_keys: BTreeSet<&str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == target)
        .map(|resource| resource.key.as_str())
        .collect();
    let source_values: std::collections::BTreeMap<&str, &str> = report
        .resources
        .iter()
        .filter(|resource| resource.locale == context.config.source_locale)
        .map(|resource| (resource.key.as_str(), resource.value.as_str()))
        .collect();

    let mut seen = BTreeSet::new();
    let max = provider.max_batch_items.min(limit.unwrap_or(usize::MAX));
    let items: Vec<JobItem> = report
        .usages
        .iter()
        .filter(|usage| {
            !target_keys.contains(usage.key.as_str()) && seen.insert(usage.key.as_str())
        })
        .filter_map(|usage| {
            source_values.get(usage.key.as_str()).map(|text| JobItem {
                key: usage.key.clone(),
                source_text: (*text).to_string(),
                status: JobItemStatus::Pending,
                suggestion: None,
                provider: None,
                issues: Vec::new(),
                error: None,
            })
        })
        .take(max)
        .collect();

    let now = now_ms();
    let job = TranslationJob {
        id: format!("job_{now}"),
        provider_id: provider_id.to_string(),
        target_locale: target,
        status: JobStatus::Pending,
        created_at: now,
        updated_at: now,
        items,
    };
    let database = Database::open(&ProjectConfig::index_path(&context.root))?;
    database.jobs().save(&context.project.id, &job)?;
    Ok(job)
}

/// Reprend un job : les items terminés sont ignorés, les échecs restent visibles.
pub fn resume_batch(root: &Path, job_id: &str) -> Result<TranslationJob, AppError> {
    let context = open_project(root)?;
    let database = Database::open(&ProjectConfig::index_path(&context.root))?;
    let mut job = database
        .jobs()
        .get(&context.project.id, job_id)?
        .ok_or_else(|| {
            AppError::Provider(localize_providers::ProviderError::Invalid(format!(
                "job introuvable : {job_id}"
            )))
        })?;
    let provider_config = find_provider(root, &job.provider_id)?;
    let provider = HttpProvider::new(provider_config)?;
    resume_with_provider(&context.root, &database, &mut job, &provider)?;
    Ok(job)
}

pub(crate) fn resume_with_provider<P: Provider + ?Sized>(
    root: &Path,
    database: &Database,
    job: &mut TranslationJob,
    provider: &P,
) -> Result<(), AppError> {
    let context = open_project(root)?;
    let profile = localize_context::load_profile(&context.root)?;
    let glossary = localize_context::load_glossary(&context.root)?;
    let memory = localize_context::load_memory(&context.root)?;
    job.status = JobStatus::Running;
    job.updated_at = now_ms();
    database.jobs().save(&context.project.id, job)?;

    for index in 0..job.items.len() {
        if job.items[index].status != JobItemStatus::Pending {
            continue;
        }
        let request = TranslationRequest {
            key: job.items[index].key.clone(),
            source_locale: context.config.source_locale.clone(),
            target_locale: job.target_locale.clone(),
            source_text: job.items[index].source_text.clone(),
            context: String::new(),
        };
        if let Some(hit) =
            localize_context::search_memory(&memory, &request.source_text, &job.target_locale)
        {
            let item = &mut job.items[index];
            item.suggestion = Some(hit.entry.target_text);
            item.provider = Some(format!("memory ({} %)", hit.score));
            item.issues.clear();
            item.status = JobItemStatus::Done;
        } else {
            match complete_and_validate(provider, &profile, &glossary, &request) {
                Ok(suggestion) => {
                    let item = &mut job.items[index];
                    item.suggestion = Some(suggestion.suggestion);
                    item.provider = Some(suggestion.provider_name);
                    item.issues = suggestion.issues;
                    item.status = JobItemStatus::Done;
                }
                Err(error) => {
                    let item = &mut job.items[index];
                    item.status = JobItemStatus::Failed;
                    item.error = Some(error.to_string());
                }
            }
        }
        job.updated_at = now_ms();
        database.jobs().save(&context.project.id, job)?;
    }

    job.status = if job.total() > 0 && job.completed() == 0 && job.failed() == job.total() {
        JobStatus::Failed
    } else {
        JobStatus::Completed
    };
    job.updated_at = now_ms();
    database.jobs().save(&context.project.id, job)?;
    Ok(())
}

pub fn list_batches(root: &Path) -> Result<Vec<TranslationJob>, AppError> {
    let context = open_project(root)?;
    let database = Database::open(&ProjectConfig::index_path(&context.root))?;
    Ok(database.jobs().list(&context.project.id)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indexing::{run_index, RunIndexOptions};
    use crate::project::{init_project, InitOptions};
    use localize_domain::{ProviderConfig, ProviderTest};
    use localize_providers::ProviderError;
    use std::cell::Cell;
    use std::fs;

    struct FakeProvider {
        config: ProviderConfig,
        calls: Cell<usize>,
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
            Ok("Traduction".into())
        }
    }

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        fs::create_dir_all(dir.path().join("locales")).unwrap();
        fs::create_dir_all(dir.path().join("src")).unwrap();
        fs::write(
            dir.path().join("locales/en.json"),
            r#"{"home":{"title":"Home"},"menu":{"save":"Save"}}"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("src/app.ts"),
            "t('home.title'); t('menu.save');",
        )
        .unwrap();
        let fake_config = FakeProvider {
            config: ProviderConfig {
                id: "fake".into(),
                name: "Fake".into(),
                endpoint: "http://127.0.0.1:1/v1".into(),
                model: "m".into(),
                api_key_env: "UNUSED".into(),
                timeout_ms: 1_000,
                max_input_chars: 4_000,
                max_batch_items: 5,
                enabled: true,
            },
            calls: Cell::new(0),
        };
        crate::providers::save_provider(dir.path(), fake_config.config).unwrap();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();
        dir
    }

    fn provider() -> FakeProvider {
        FakeProvider {
            config: ProviderConfig {
                id: "fake".into(),
                name: "Fake".into(),
                endpoint: "http://127.0.0.1:1/v1".into(),
                model: "m".into(),
                api_key_env: "UNUSED".into(),
                timeout_ms: 1_000,
                max_input_chars: 4_000,
                max_batch_items: 5,
                enabled: true,
            },
            calls: Cell::new(0),
        }
    }

    #[test]
    fn starts_and_resumes_a_job_idempotently() {
        let dir = project();
        fs::write(
            dir.path().join("locales/fr.json"),
            r#"{"home":{"title":"Accueil"}}"#,
        )
        .unwrap();
        run_index(dir.path(), RunIndexOptions::default()).unwrap();

        let mut job = start_batch(dir.path(), "fake", Locale::parse("fr").unwrap(), None).unwrap();
        assert_eq!(job.total(), 1);
        assert_eq!(job.items[0].key, "menu.save");
        assert_eq!(job.status, JobStatus::Pending);

        crate::memory::approve_memory(
            dir.path(),
            "Save",
            "Enregistrer",
            Locale::parse("fr").unwrap(),
            Some("menu.save".into()),
            Some("manual".into()),
        )
        .unwrap();

        let context = open_project(dir.path()).unwrap();
        let database = Database::open(&ProjectConfig::index_path(&context.root)).unwrap();
        let fake = provider();
        resume_with_provider(dir.path(), &database, &mut job, &fake).unwrap();
        assert_eq!(job.status, JobStatus::Completed);
        assert_eq!(job.completed(), 1);
        assert_eq!(fake.calls.get(), 0);
        assert!(job.items[0].provider.as_deref().unwrap().contains("memory"));

        resume_with_provider(dir.path(), &database, &mut job, &fake).unwrap();
        assert_eq!(fake.calls.get(), 0);
        assert_eq!(list_batches(dir.path()).unwrap().len(), 1);
    }
}
