use std::fs;
use std::path::Path;

use localize_domain::{GlossaryTerm, TranslationMemoryEntry};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::project::open_project;
use crate::time::now_ms;

pub const SHARE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareBundle {
    pub schema_version: u32,
    pub exported_at: i64,
    pub glossary: Vec<GlossaryTerm>,
    pub memory: Vec<TranslationMemoryEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareStats {
    pub glossary: usize,
    pub memory: usize,
}

/// Export explicite : uniquement glossaire et mémoire, jamais la config ni des secrets.
pub fn export_share(root: &Path, file: &Path) -> Result<ShareBundle, AppError> {
    let context = open_project(root)?;
    let bundle = ShareBundle {
        schema_version: SHARE_SCHEMA_VERSION,
        exported_at: now_ms(),
        glossary: localize_context::load_glossary(&context.root)?,
        memory: localize_context::load_memory(&context.root)?,
    };
    let mut bytes = serde_json::to_vec_pretty(&bundle).expect("bundle sérialisable");
    bytes.push(b'\n');
    localize_resources::write_atomic_bytes(file, &bytes, None)?;
    Ok(bundle)
}

/// Import explicite : fusionne sans écraser les entrées locales.
pub fn import_share(root: &Path, file: &Path) -> Result<ShareStats, AppError> {
    let context = open_project(root)?;
    let bytes = fs::read(file).map_err(|source| AppError::Io {
        path: file.to_path_buf(),
        source,
    })?;
    let bundle: ShareBundle = serde_json::from_slice(&bytes).map_err(|source| AppError::Json {
        path: file.to_path_buf(),
        source,
    })?;
    if bundle.schema_version != SHARE_SCHEMA_VERSION {
        return Err(AppError::Domain(
            localize_domain::DomainError::InvalidConfig(format!(
                "bundle de partage version {} non supporté (attendu {})",
                bundle.schema_version, SHARE_SCHEMA_VERSION
            )),
        ));
    }

    let mut glossary = localize_context::load_glossary(&context.root)?;
    for term in &bundle.glossary {
        localize_context::upsert_term(&mut glossary, term.clone())?;
    }
    localize_context::save_glossary(&context.root, &glossary)?;

    let mut memory = localize_context::load_memory(&context.root)?;
    for entry in &bundle.memory {
        localize_context::add_entry(&mut memory, entry.clone())?;
    }
    localize_context::save_memory(&context.root, &memory)?;

    Ok(ShareStats {
        glossary: bundle.glossary.len(),
        memory: bundle.memory.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::approve_memory;
    use crate::project::{init_project, InitOptions};
    use localize_domain::{GlossaryTerm, Locale};

    #[test]
    fn exports_and_imports_between_projects() {
        let source = tempfile::tempdir().unwrap();
        init_project(source.path(), InitOptions::default()).unwrap();
        crate::context::add_glossary_term(
            source.path(),
            GlossaryTerm {
                source_term: "workspace".into(),
                locale: Locale::parse("fr").unwrap(),
                preferred: "espace de travail".into(),
                forbidden: vec!["atelier".into()],
                definition: String::new(),
                notes: String::new(),
            },
        )
        .unwrap();
        approve_memory(
            source.path(),
            "Home",
            "Accueil",
            Locale::parse("fr").unwrap(),
            None,
            Some("manual".into()),
        )
        .unwrap();

        let bundle_path = source.path().join("share.json");
        let bundle = export_share(source.path(), &bundle_path).unwrap();
        assert_eq!(bundle.glossary.len(), 1);
        assert_eq!(bundle.memory.len(), 1);

        let target = tempfile::tempdir().unwrap();
        init_project(target.path(), InitOptions::default()).unwrap();
        let stats = import_share(target.path(), &bundle_path).unwrap();
        assert_eq!(stats.glossary, 1);
        assert_eq!(stats.memory, 1);
        assert_eq!(
            localize_context::load_glossary(target.path())
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            localize_context::load_memory(target.path()).unwrap().len(),
            1
        );

        let again = import_share(target.path(), &bundle_path).unwrap();
        assert_eq!(again, stats);
        assert_eq!(
            localize_context::load_memory(target.path()).unwrap().len(),
            1
        );
    }

    #[test]
    fn rejects_an_unknown_schema() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        let file = dir.path().join("bad.json");
        fs::write(
            &file,
            r#"{"schema_version":99,"exported_at":0,"glossary":[],"memory":[]}"#,
        )
        .unwrap();
        assert!(import_share(dir.path(), &file).is_err());
    }
}
