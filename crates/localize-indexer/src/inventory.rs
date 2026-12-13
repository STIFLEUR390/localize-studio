use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use ignore::Match;
use localize_domain::{
    EntryStatus, ExclusionReason, InventoryEntry, InventoryReport, ProjectConfig,
};

use crate::error::IndexerError;

/// Répertoires techniques jamais descendus, sauf inclusion forcée.
pub const DEFAULT_IGNORED_DIRS: &[&str] = &[".git", ".localize", "node_modules", ".venv", "target"];

const MAX_PROBE_BYTES: usize = 8 * 1024;

struct Rules {
    forced: GlobSet,
    forced_patterns: Vec<String>,
    excludes: GlobSet,
    localize: Option<Gitignore>,
}

impl Rules {
    fn new(root: &Path, config: &ProjectConfig) -> Result<Self, IndexerError> {
        Ok(Self {
            forced: build_globset(&config.forced_includes)?,
            forced_patterns: config.forced_includes.clone(),
            excludes: build_globset(&config.excludes)?,
            localize: load_gitignore(root, ".localizeignore")?,
        })
    }

    fn matched(set: &GlobSet, patterns: &[String], rel: &str) -> Option<String> {
        set.matches(rel)
            .first()
            .map(|index| patterns[*index].clone())
    }

    /// Vrai si un motif forcé peut encore correspondre sous ce répertoire.
    fn forced_may_match(&self, rel: &str) -> bool {
        let prefix = format!("{rel}/");
        self.forced_patterns.iter().any(|pattern| {
            let literal = pattern
                .split(['*', '?', '[', '{'])
                .next()
                .unwrap_or_default();
            literal.is_empty()
                || literal.starts_with(&prefix)
                || rel.starts_with(literal.trim_end_matches('/'))
        })
    }
}

#[derive(Default)]
struct IgnoreStack {
    layers: Vec<(PathBuf, Gitignore)>,
}

impl IgnoreStack {
    fn push_for_dir(&mut self, dir: &Path) -> Result<(), IndexerError> {
        if let Some(matcher) = load_gitignore(dir, ".gitignore")? {
            self.layers.push((dir.to_path_buf(), matcher));
        }
        Ok(())
    }

    fn pop(&mut self, dir: &Path) {
        if self.layers.last().is_some_and(|(base, _)| base == dir) {
            self.layers.pop();
        }
    }

    /// Motif `.gitignore` qui exclut ce chemin, en respectant la précédence
    /// du fichier le plus proche.
    fn matched(&self, path: &Path, is_dir: bool) -> Option<String> {
        for (_, matcher) in self.layers.iter().rev() {
            match matcher.matched_path_or_any_parents(path, is_dir) {
                Match::Ignore(glob) => return Some(glob.original().to_string()),
                Match::Whitelist(_) => return None,
                Match::None => {}
            }
        }
        None
    }
}

fn build_globset(patterns: &[String]) -> Result<GlobSet, IndexerError> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = GlobBuilder::new(pattern)
            .build()
            .map_err(|source| IndexerError::Glob {
                pattern: pattern.clone(),
                source,
            })?;
        builder.add(glob);
    }
    builder.build().map_err(|source| IndexerError::Glob {
        pattern: patterns.join(", "),
        source,
    })
}

fn load_gitignore(dir: &Path, filename: &str) -> Result<Option<Gitignore>, IndexerError> {
    let path = dir.join(filename);
    if !path.is_file() {
        return Ok(None);
    }
    let mut builder = GitignoreBuilder::new(dir);
    if let Some(source) = builder.add(&path) {
        return Err(IndexerError::Ignore {
            path: path.clone(),
            source,
        });
    }
    let matcher = builder.build().map_err(|source| IndexerError::Ignore {
        path: path.clone(),
        source,
    })?;
    Ok(Some(matcher))
}

/// Inventorie chaque chemin du projet et explique son statut.
pub fn inventory(root: &Path, config: &ProjectConfig) -> Result<InventoryReport, IndexerError> {
    let root = fs::canonicalize(root).map_err(|_| IndexerError::RootMissing(root.into()))?;
    if !root.is_dir() {
        return Err(IndexerError::RootMissing(root));
    }
    let rules = Rules::new(&root, config)?;
    let mut stack = IgnoreStack::default();
    stack.push_for_dir(&root)?;
    let mut entries = Vec::new();
    let mut visited = 0u64;
    walk(
        &root,
        &root,
        &rules,
        config,
        &mut stack,
        &mut entries,
        0,
        &mut visited,
    )?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(InventoryReport {
        root: root.to_string_lossy().into_owned(),
        entries,
    })
}

#[allow(clippy::too_many_arguments)]
fn walk(
    dir: &Path,
    root: &Path,
    rules: &Rules,
    config: &ProjectConfig,
    stack: &mut IgnoreStack,
    entries: &mut Vec<InventoryEntry>,
    depth: u32,
    visited: &mut u64,
) -> Result<(), IndexerError> {
    if depth > config.max_depth {
        return Err(IndexerError::LimitExceeded {
            kind: "profondeur de répertoires".into(),
            limit: config.max_depth as u64,
        });
    }
    let mut children: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|source| IndexerError::Io {
            path: dir.to_path_buf(),
            source,
        })?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    children.sort();

    for path in children {
        *visited += 1;
        if *visited > config.max_entries {
            return Err(IndexerError::LimitExceeded {
                kind: "nombre de chemins visités".into(),
                limit: config.max_entries,
            });
        }
        let rel = relative_path(root, &path);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(_) => {
                entries.push(ignored(&rel, false, ExclusionReason::SpecialFile));
                continue;
            }
        };
        let file_type = metadata.file_type();

        if file_type.is_symlink() {
            entries.push(ignored(
                &rel,
                file_type.is_dir(),
                ExclusionReason::SymbolicLink,
            ));
            continue;
        }
        if file_type.is_dir() {
            let (verdict, descend) = classify_dir(&path, &rel, rules, stack, config);
            if let Some(entry) = verdict {
                entries.push(entry);
            }
            if descend {
                stack.push_for_dir(&path)?;
                walk(
                    &path,
                    root,
                    rules,
                    config,
                    stack,
                    entries,
                    depth + 1,
                    visited,
                )?;
                stack.pop(&path);
            }
            continue;
        }
        if !file_type.is_file() {
            entries.push(ignored(&rel, false, ExclusionReason::SpecialFile));
            continue;
        }
        entries.push(classify_file(&path, &rel, &metadata, rules, stack, config));
    }
    Ok(())
}

fn classify_dir(
    path: &Path,
    rel: &str,
    rules: &Rules,
    stack: &IgnoreStack,
    config: &ProjectConfig,
) -> (Option<InventoryEntry>, bool) {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if DEFAULT_IGNORED_DIRS.contains(&name) {
        let is_private = name == ".git" || name == ".localize";
        let descend = !is_private && rules.forced_may_match(rel);
        return (
            Some(ignored(
                rel,
                true,
                ExclusionReason::DefaultDirectory { name: name.into() },
            )),
            descend,
        );
    }
    if let Some(pattern) = Rules::matched(&rules.excludes, &config.excludes, rel) {
        return (
            Some(ignored(
                rel,
                true,
                ExclusionReason::ConfigExclude { pattern },
            )),
            rules.forced_may_match(rel),
        );
    }
    if let Some(pattern) = stack.matched(path, true) {
        return (
            Some(ignored(rel, true, ExclusionReason::GitIgnore { pattern })),
            rules.forced_may_match(rel),
        );
    }
    (None, true)
}

fn classify_file(
    path: &Path,
    rel: &str,
    metadata: &fs::Metadata,
    rules: &Rules,
    stack: &IgnoreStack,
    config: &ProjectConfig,
) -> InventoryEntry {
    let forced = Rules::matched(&rules.forced, &rules.forced_patterns, rel);
    let ignored_by = Rules::matched(&rules.excludes, &config.excludes, rel)
        .map(|pattern| ExclusionReason::ConfigExclude { pattern })
        .or_else(|| {
            stack
                .matched(path, false)
                .map(|pattern| ExclusionReason::GitIgnore { pattern })
        })
        .or_else(|| {
            rules
                .localize
                .as_ref()
                .and_then(|matcher| match matcher.matched(path, false) {
                    Match::Ignore(glob) => Some(ExclusionReason::LocalizeIgnore {
                        pattern: glob.original().to_string(),
                    }),
                    _ => None,
                })
        });

    if let Some(reason) = ignored_by {
        if forced.is_none() {
            return ignored(rel, false, reason);
        }
    }
    if is_secret(path) {
        return ignored(rel, false, ExclusionReason::SecretFile);
    }
    if metadata.len() > config.max_file_size {
        return ignored(
            rel,
            false,
            ExclusionReason::TooLarge {
                size: metadata.len(),
                limit: config.max_file_size,
            },
        );
    }
    match is_binary(path) {
        Ok(true) => return ignored(rel, false, ExclusionReason::BinaryFile),
        Ok(false) => {}
        Err(_) => return ignored(rel, false, ExclusionReason::SpecialFile),
    }
    InventoryEntry {
        path: rel.to_string(),
        is_dir: false,
        status: if forced.is_some() {
            EntryStatus::ForcedInclude
        } else {
            EntryStatus::Included
        },
        reason: forced.map(|pattern| ExclusionReason::ForcedInclude { pattern }),
    }
}

fn ignored(path: &str, is_dir: bool, reason: ExclusionReason) -> InventoryEntry {
    InventoryEntry {
        path: path.to_string(),
        is_dir,
        status: EntryStatus::Ignored,
        reason: Some(reason),
    }
}

/// Explique le statut d'un chemin précis avec les mêmes règles que l'inventaire.
pub fn explain_path(
    root: &Path,
    config: &ProjectConfig,
    target: &Path,
) -> Result<InventoryEntry, IndexerError> {
    let root = fs::canonicalize(root).map_err(|_| IndexerError::RootMissing(root.into()))?;
    let candidate = if target.is_absolute() {
        target.to_path_buf()
    } else {
        root.join(target)
    };
    let metadata = fs::symlink_metadata(&candidate)
        .map_err(|_| IndexerError::PathMissing(candidate.clone()))?;
    let rel = if candidate.starts_with(&root) {
        relative_path(&root, &candidate)
    } else {
        candidate.to_string_lossy().replace('\\', "/")
    };

    if !candidate.starts_with(&root) {
        return Ok(ignored(&rel, false, ExclusionReason::OutsideRoot));
    }
    let rules = Rules::new(&root, config)?;
    let mut stack = IgnoreStack::default();
    stack.push_for_dir(&root)?;

    let parent_rel = Path::new(&rel).parent().unwrap_or(Path::new(""));
    let mut current = root.clone();
    for component in parent_rel.components() {
        current.push(component);
        let dir_rel = relative_path(&root, &current);
        let (verdict, descend) = classify_dir(&current, &dir_rel, &rules, &stack, config);
        if let Some(entry) = verdict {
            if !descend {
                return Ok(InventoryEntry {
                    path: rel,
                    is_dir: metadata.is_dir(),
                    status: EntryStatus::Ignored,
                    reason: entry.reason,
                });
            }
        }
        stack.push_for_dir(&current)?;
    }

    if metadata.file_type().is_symlink() {
        return Ok(ignored(&rel, false, ExclusionReason::SymbolicLink));
    }
    if metadata.is_dir() {
        let (verdict, _) = classify_dir(&candidate, &rel, &rules, &stack, config);
        return Ok(verdict.unwrap_or(InventoryEntry {
            path: rel,
            is_dir: true,
            status: EntryStatus::Included,
            reason: None,
        }));
    }
    if !metadata.is_file() {
        return Ok(ignored(&rel, false, ExclusionReason::SpecialFile));
    }
    Ok(classify_file(
        &candidate, &rel, &metadata, &rules, &stack, config,
    ))
}

fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn is_secret(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let sensitive_extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "pem" | "key" | "p12" | "pfx" | "keystore" | "jks"
            )
        })
        .unwrap_or(false);
    name == ".env"
        || name.starts_with(".env.")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || name.starts_with("id_ecdsa")
        || name.starts_with("id_dsa")
        || sensitive_extension
}

fn is_binary(path: &Path) -> Result<bool, IndexerError> {
    let mut file = fs::File::open(path).map_err(|source| IndexerError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut buffer = [0u8; MAX_PROBE_BYTES];
    let read = file.read(&mut buffer).map_err(|source| IndexerError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(buffer[..read].contains(&0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use localize_domain::Locale;

    fn config() -> ProjectConfig {
        ProjectConfig::new(
            Locale::parse("en").unwrap(),
            vec![Locale::parse("fr").unwrap()],
        )
    }

    fn write(root: &Path, rel: &str, contents: &[u8]) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn entry<'a>(report: &'a InventoryReport, path: &str) -> &'a InventoryEntry {
        report
            .entries
            .iter()
            .find(|entry| entry.path == path)
            .unwrap_or_else(|| panic!("missing entry {path}"))
    }

    #[test]
    fn reports_every_file_with_its_reason() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, ".gitignore", b"*.log\nbuild/\n");
        write(root, ".localizeignore", b"generated.md\n");
        write(root, "src/app.ts", b"export const x = 1;\n");
        write(root, "debug.log", b"noise\n");
        write(root, "generated.md", b"generated\n");
        write(root, "build/out.js", b"bundled\n");
        write(root, "assets/logo.bin", b"\x00\x01\x02");
        write(root, ".env", b"SECRET=1\n");
        write(root, ".git/config", b"[core]\n");

        let mut config = config();
        config.excludes.push("*.tmp".into());
        write(root, "draft.tmp", b"tmp\n");

        let report = inventory(root, &config).unwrap();

        assert_eq!(entry(&report, "src/app.ts").status, EntryStatus::Included);
        assert!(matches!(
            entry(&report, "debug.log").reason,
            Some(ExclusionReason::GitIgnore { .. })
        ));
        assert!(matches!(
            entry(&report, "generated.md").reason,
            Some(ExclusionReason::LocalizeIgnore { .. })
        ));
        assert!(matches!(
            entry(&report, "build").reason,
            Some(ExclusionReason::GitIgnore { .. })
        ));
        assert_eq!(
            entry(&report, "assets/logo.bin").reason,
            Some(ExclusionReason::BinaryFile)
        );
        assert_eq!(
            entry(&report, ".env").reason,
            Some(ExclusionReason::SecretFile)
        );
        assert!(matches!(
            entry(&report, ".git").reason,
            Some(ExclusionReason::DefaultDirectory { .. })
        ));
        assert!(matches!(
            entry(&report, "draft.tmp").reason,
            Some(ExclusionReason::ConfigExclude { .. })
        ));
        assert_eq!(entry(&report, "src/app.ts").status, EntryStatus::Included);
    }

    #[test]
    fn forced_include_overrides_ignore_but_not_secrets() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, ".gitignore", b"vendor/\n");
        write(root, "vendor/lib/keep.ts", b"export const y = 2;\n");
        write(root, "vendor/lib/drop.ts", b"export const z = 3;\n");
        write(root, "vendor/.env", b"SECRET=1\n");

        let mut config = config();
        config.forced_includes.push("vendor/lib/keep.ts".into());
        config.forced_includes.push("vendor/.env".into());

        let report = inventory(root, &config).unwrap();

        assert_eq!(
            entry(&report, "vendor/lib/keep.ts").status,
            EntryStatus::ForcedInclude
        );
        assert!(matches!(
            entry(&report, "vendor/lib/drop.ts").reason,
            Some(ExclusionReason::GitIgnore { .. })
        ));
        assert_eq!(
            entry(&report, "vendor/.env").reason,
            Some(ExclusionReason::SecretFile)
        );
    }

    #[test]
    fn honors_nested_gitignore() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "packages/app/.gitignore", b"dist/\n");
        write(root, "packages/app/src/index.ts", b"export {};\n");
        write(root, "packages/app/dist/index.js", b"bundled\n");

        let report = inventory(root, &config()).unwrap();

        assert_eq!(
            entry(&report, "packages/app/src/index.ts").status,
            EntryStatus::Included
        );
        assert!(matches!(
            entry(&report, "packages/app/dist").reason,
            Some(ExclusionReason::GitIgnore { .. })
        ));
    }

    #[test]
    fn skips_large_files_with_an_explicit_reason() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "big.ts", b"0123456789");
        let mut config = config();
        config.max_file_size = 4;

        let report = inventory(root, &config).unwrap();
        assert!(matches!(
            entry(&report, "big.ts").reason,
            Some(ExclusionReason::TooLarge { .. })
        ));
    }

    #[test]
    fn enforces_entry_and_depth_limits() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "a.ts", b"export {};\n");
        write(root, "b.ts", b"export {};\n");
        write(root, "c.ts", b"export {};\n");
        let mut limited = config();
        limited.max_entries = 2;
        assert!(matches!(
            inventory(root, &limited),
            Err(IndexerError::LimitExceeded { .. })
        ));

        let deep = tempfile::tempdir().unwrap();
        write(deep.path(), "nested/deep/a.ts", b"export {};\n");
        let mut limited = config();
        limited.max_depth = 1;
        assert!(matches!(
            inventory(deep.path(), &limited),
            Err(IndexerError::LimitExceeded { .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "real.ts", b"export {};\n");
        std::os::unix::fs::symlink(root.join("real.ts"), root.join("link.ts")).unwrap();

        let report = inventory(root, &config()).unwrap();
        assert_eq!(
            entry(&report, "link.ts").reason,
            Some(ExclusionReason::SymbolicLink)
        );
    }

    #[test]
    fn explain_returns_the_same_verdict_as_the_walk() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, ".gitignore", b"*.log\n");
        write(root, "src/app.ts", b"export {};\n");
        write(root, "debug.log", b"noise\n");
        let config = config();

        let report = inventory(root, &config).unwrap();
        for path in ["src/app.ts", "debug.log"] {
            let explained = explain_path(root, &config, Path::new(path)).unwrap();
            assert_eq!(explained, *entry(&report, path));
        }
    }

    #[test]
    fn explain_reports_paths_outside_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        write(outside.path(), "secret.ts", b"export {};\n");
        let target = fs::canonicalize(outside.path().join("secret.ts")).unwrap();
        let explained = explain_path(dir.path(), &config(), &target).unwrap();
        assert_eq!(explained.reason, Some(ExclusionReason::OutsideRoot));
    }
}
