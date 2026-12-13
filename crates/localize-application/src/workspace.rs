use std::fs;
use std::path::{Path, PathBuf};

use localize_domain::{CoverageStats, Issue, Severity};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::project::open_project;
use crate::time::now_ms;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceProject {
    pub root: String,
    pub name: String,
    pub added_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(default)]
    pub projects: Vec<WorkspaceProject>,
}

/// Registre local des projets, indépendant des index de chaque projet.
#[derive(Debug, Clone)]
pub struct WorkspaceStore {
    path: PathBuf,
}

impl WorkspaceStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn default_path() -> PathBuf {
        if let Ok(home) = std::env::var("LOCALIZE_HOME") {
            return PathBuf::from(home).join("projects.json");
        }
        if let Ok(data) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(data).join("localize-studio/projects.json");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/localize-studio/projects.json");
        }
        PathBuf::from(".localize-workspace/projects.json")
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Workspace, AppError> {
        if !self.path.is_file() {
            return Ok(Workspace::default());
        }
        let bytes = fs::read(&self.path).map_err(|source| AppError::Io {
            path: self.path.clone(),
            source,
        })?;
        serde_json::from_slice(&bytes).map_err(|source| AppError::Json {
            path: self.path.clone(),
            source,
        })
    }

    fn save(&self, workspace: &Workspace) -> Result<(), AppError> {
        let mut bytes = serde_json::to_vec_pretty(workspace).expect("workspace sérialisable");
        bytes.push(b'\n');
        localize_resources::write_atomic_bytes(&self.path, &bytes, None)?;
        Ok(())
    }

    pub fn add(&self, root: &Path) -> Result<Workspace, AppError> {
        let context = open_project(root)?;
        let canonical = context.root.to_string_lossy().into_owned();
        let mut workspace = self.load()?;
        if workspace
            .projects
            .iter()
            .all(|project| project.root != canonical)
        {
            let name = context
                .root
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("projet")
                .to_string();
            workspace.projects.push(WorkspaceProject {
                root: canonical,
                name,
                added_at: now_ms(),
            });
            workspace
                .projects
                .sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
            self.save(&workspace)?;
        }
        Ok(workspace)
    }

    pub fn remove(&self, root: &Path) -> Result<Workspace, AppError> {
        let canonical = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let canonical = canonical.to_string_lossy().into_owned();
        let mut workspace = self.load()?;
        workspace
            .projects
            .retain(|project| project.root != canonical);
        self.save(&workspace)?;
        Ok(workspace)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectReport {
    pub root: String,
    pub name: String,
    pub available: bool,
    pub message: Option<String>,
    pub file_count: u64,
    pub resource_keys: u64,
    pub missing_usages: u64,
    pub hardcoded: u64,
    pub errors: u64,
    pub warnings: u64,
    pub memory_entries: u64,
    pub qa_rules: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceReport {
    pub generated_at: i64,
    pub projects: Vec<ProjectReport>,
}

pub fn project_report(root: &Path) -> Result<ProjectReport, AppError> {
    let context = open_project(root)?;
    let status = crate::project_status(&context.root)?;
    let scan = match crate::scan_report(&context.root) {
        Ok(report) => Some(report),
        Err(AppError::NoExtraction) => None,
        Err(error) => return Err(error),
    };
    let issues: Vec<Issue> = if scan.is_some() {
        crate::validate_project(&context.root)?
    } else {
        Vec::new()
    };
    let memory = localize_context::load_memory(&context.root)?;
    let rules = crate::qa_rules::load(&context.root)?;
    let coverage = scan
        .as_ref()
        .map(|report| report.coverage.clone())
        .unwrap_or_else(CoverageStats::default);
    Ok(ProjectReport {
        root: context.root.to_string_lossy().into_owned(),
        name: context
            .root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("projet")
            .to_string(),
        available: true,
        message: None,
        file_count: status.file_count,
        resource_keys: coverage.resource_keys,
        missing_usages: coverage.missing_usages,
        hardcoded: coverage.hardcoded,
        errors: issues
            .iter()
            .filter(|issue| issue.severity == Severity::Error)
            .count() as u64,
        warnings: issues
            .iter()
            .filter(|issue| issue.severity == Severity::Warning)
            .count() as u64,
        memory_entries: memory.len() as u64,
        qa_rules: rules.len() as u64,
    })
}

pub fn workspace_report_with(store: &WorkspaceStore) -> Result<WorkspaceReport, AppError> {
    let workspace = store.load()?;
    let mut projects = Vec::new();
    for project in workspace.projects {
        match project_report(Path::new(&project.root)) {
            Ok(mut report) => {
                report.name = project.name;
                projects.push(report);
            }
            Err(error) => projects.push(ProjectReport {
                root: project.root,
                name: project.name,
                available: false,
                message: Some(error.to_string()),
                ..ProjectReport::default()
            }),
        }
    }
    Ok(WorkspaceReport {
        generated_at: now_ms(),
        projects,
    })
}

pub fn workspace_report() -> Result<WorkspaceReport, AppError> {
    workspace_report_with(&WorkspaceStore::new(WorkspaceStore::default_path()))
}

pub fn workspace_projects() -> Result<Workspace, AppError> {
    WorkspaceStore::new(WorkspaceStore::default_path()).load()
}

pub fn workspace_add(root: &Path) -> Result<Workspace, AppError> {
    WorkspaceStore::new(WorkspaceStore::default_path()).add(root)
}

pub fn workspace_remove(root: &Path) -> Result<Workspace, AppError> {
    WorkspaceStore::new(WorkspaceStore::default_path()).remove(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{init_project, InitOptions};

    #[test]
    fn adds_lists_and_removes_a_project() {
        let registry = tempfile::tempdir().unwrap();
        let store = WorkspaceStore::new(registry.path().join("projects.json"));
        let project = tempfile::tempdir().unwrap();
        init_project(project.path(), InitOptions::default()).unwrap();

        let workspace = store.add(project.path()).unwrap();
        assert_eq!(workspace.projects.len(), 1);
        assert_eq!(store.load().unwrap().projects.len(), 1);
        store.add(project.path()).unwrap();
        assert_eq!(store.load().unwrap().projects.len(), 1);

        store.remove(project.path()).unwrap();
        assert!(store.load().unwrap().projects.is_empty());
    }

    #[test]
    fn reports_an_indexed_project() {
        let dir = tempfile::tempdir().unwrap();
        init_project(dir.path(), InitOptions::default()).unwrap();
        std::fs::create_dir_all(dir.path().join("locales")).unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(
            dir.path().join("locales/en.json"),
            r#"{"home":{"title":"Home"}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.path().join("locales/fr.json"),
            r#"{"home":{"title":"Accueil"}}"#,
        )
        .unwrap();
        std::fs::write(dir.path().join("src/app.ts"), "t('home.title');").unwrap();
        crate::run_index(dir.path(), crate::RunIndexOptions::default()).unwrap();

        let report = project_report(dir.path()).unwrap();
        assert!(report.available);
        assert_eq!(report.file_count, 3);
        assert_eq!(report.resource_keys, 2);
        assert_eq!(report.errors, 0);
    }

    #[test]
    fn workspace_report_marks_unavailable_projects() {
        let registry = tempfile::tempdir().unwrap();
        let store = WorkspaceStore::new(registry.path().join("projects.json"));
        let project = tempfile::tempdir().unwrap();
        init_project(project.path(), InitOptions::default()).unwrap();
        store.add(project.path()).unwrap();

        let report = workspace_report_with(&store).unwrap();
        assert_eq!(report.projects.len(), 1);
        assert!(report.projects[0].available);

        std::fs::remove_file(project.path().join(".localize/config.json")).unwrap();
        let report = workspace_report_with(&store).unwrap();
        assert!(!report.projects[0].available);
    }
}
