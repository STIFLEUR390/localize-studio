use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use localize_application::{
    add_qa_rule, apply_change, apply_codemod, approve_memory, explain_ignore, export_share,
    import_share, init_project, list_batches, memory, preview_codemod, open_project, preview_change, project_report,
    project_status, qa_rules, remove_qa_rule, resolve_project_file, resume_batch, rollback_change,
    run_index, scan_report, search_memory, start_batch, translate_string, update_config,
    validate_project, workspace_add, workspace_projects, workspace_remove, workspace_report,
    AppError, ConfigPatch, InitOptions, RunIndexOptions, StatusView,
};
use localize_domain::{DomainError, Issue, Locale, ProjectConfig, Severity};
use localize_resources::ResourceDocument;

/// Sorties stables : 0 succès, 1 erreur d'exécution, 2 configuration invalide,
/// 3 problèmes détectés (QA).
const EXIT_RUNTIME: u8 = 1;
const EXIT_CONFIG: u8 = 2;
const EXIT_ISSUES: u8 = 3;
/// Version du contrat JSON destiné aux agents.
const SCHEMA_VERSION: u32 = 1;

#[derive(Parser)]
#[command(
    name = "localize",
    version,
    about = "Localize Studio — index de localisation déterministe"
)]
struct Cli {
    /// Racine du projet (défaut : répertoire courant).
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Crée `.localize/config.json`.
    Init {
        #[arg(long)]
        source_locale: Option<String>,
        #[arg(long = "target-locale")]
        target_locales: Vec<String>,
        /// Écrase une configuration existante.
        #[arg(long)]
        force: bool,
    },
    /// Affiche ou modifie la configuration.
    Config {
        #[arg(long)]
        json: bool,
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    /// Inventorie, hache et indexe le projet.
    Index {
        /// Réindexe tout, même les fichiers inchangés.
        #[arg(long)]
        full: bool,
        /// Sous-chemins à indexer (répétable).
        #[arg(long = "path")]
        paths: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    /// Affiche l'état de l'index.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Explique pourquoi un chemin est inclus ou ignoré.
    #[command(name = "explain-ignore")]
    ExplainIgnore {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Affiche le dernier rapport d'extraction et de couverture.
    Scan {
        #[arg(long)]
        json: bool,
    },
    /// Lance la QA déterministe sur la dernière analyse.
    Validate {
        #[arg(long)]
        json: bool,
    },
    /// Prépare ou applique un changement de ressource avec diff et hash.
    Plan {
        #[command(subcommand)]
        action: PlanAction,
    },
    /// Exporte ou importe un bundle glossaire + mémoire (action explicite).
    Share {
        #[command(subcommand)]
        action: ShareAction,
    },
    /// Gère le registre multi-projets.
    Projects {
        #[command(subcommand)]
        action: ProjectsAction,
    },
    /// Produit un rapport du projet ou de tous les projets enregistrés.
    Report {
        #[arg(long)]
        workspace: bool,
        #[arg(long)]
        json: bool,
    },
    /// Indexe, valide et rapporte pour la CI (code 3 si problèmes).
    Ci {
        #[arg(long)]
        full: bool,
        #[arg(long)]
        json: bool,
    },
    /// Gère les règles QA personnalisées.
    QaRules {
        #[command(subcommand)]
        action: QaRulesAction,
    },
    /// Gère la mémoire de traduction approuvée.
    Memory {
        #[command(subcommand)]
        action: MemoryAction,
    },
    /// Remplace un texte en dur Vue par `{{ $t('clé') }}` et prépare les ressources.
    Codemod {
        #[command(subcommand)]
        action: CodemodAction,
    },
    /// Traduit une chaîne ou un lot via un provider configuré.
    Translate {
        #[command(subcommand)]
        action: TranslateAction,
    },
    /// Restaure une sauvegarde créée par `plan apply`.
    Rollback {
        backup: String,
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Importe (via index), exporte ou édite un fichier de ressources JSON.
    Resources {
        #[command(subcommand)]
        action: ResourcesAction,
    },
}

#[derive(Subcommand)]
enum ResourcesAction {
    /// Affiche le JSON normalisé ou l'écrit dans un fichier.
    Export {
        file: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        /// Écrase la sortie si elle existe déjà.
        #[arg(long)]
        force: bool,
    },
    /// Change une clé : aperçu du diff par défaut, `--write` pour appliquer.
    Set {
        file: PathBuf,
        key: String,
        value: String,
        #[arg(long)]
        write: bool,
    },
    /// Vérifie qu'un fichier de ressources est lisible.
    Validate { file: PathBuf },
}

#[derive(Subcommand)]
enum ShareAction {
    Export {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Import {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum ProjectsAction {
    List {
        #[arg(long)]
        json: bool,
    },
    Add {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Remove {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum QaRulesAction {
    List {
        #[arg(long)]
        json: bool,
    },
    /// Ajoute ou remplace les règles d'un fichier JSON (tableau de règles).
    AddFile {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Remove {
        id: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum MemoryAction {
    /// Liste les traductions approuvées.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Cherche une traduction exacte ou proche.
    Search {
        text: String,
        #[arg(long)]
        locale: String,
        #[arg(long)]
        json: bool,
    },
    /// Ajoute une traduction approuvée (action humaine explicite).
    Add {
        source: String,
        target: String,
        #[arg(long)]
        locale: String,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum CodemodAction {
    /// Construit un plan multi-fichiers avec diff et hashes, sans écrire.
    Preview {
        file: PathBuf,
        text: String,
        key: String,
        value: String,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Applique un plan si tous les hashes correspondent encore.
    Apply {
        plan: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum TranslateAction {
    /// Traduit une chaîne unique (aperçu du prompt possible dans le Desktop).
    String {
        #[arg(long)]
        provider: String,
        #[arg(long)]
        locale: String,
        #[arg(long, default_value = "")]
        key: String,
        #[arg(long)]
        text: String,
        #[arg(long, default_value = "")]
        context: String,
        #[arg(long)]
        json: bool,
    },
    /// Crée et exécute un lot, ou reprend un job existant.
    Batch {
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        locale: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        resume: Option<String>,
        /// Crée le job sans l'exécuter.
        #[arg(long)]
        queue: bool,
        #[arg(long)]
        json: bool,
    },
    /// Liste les jobs de traduction persistés.
    Jobs {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum PlanAction {
    /// Construit le plan et affiche le diff, sans écrire.
    Preview {
        file: PathBuf,
        key: String,
        value: String,
        #[arg(long)]
        json: bool,
    },
    /// Applique si le hash attendu correspond au fichier courant.
    Apply {
        file: PathBuf,
        key: String,
        value: String,
        #[arg(long)]
        hash: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Modifie une clé : source-locale, target-locales, forced-includes,
    /// excludes, max-file-size.
    Set { key: String, value: String },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = std::env::args().any(|argument| argument == "--json");
    let command = command_name(&cli.command);
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            if json {
                print_error(command, &error);
            } else {
                eprintln!("erreur : {error}");
            }
            ExitCode::from(exit_code(&error))
        }
    }
}

fn command_name(command: &Command) -> &'static str {
    match command {
        Command::Init { .. } => "init",
        Command::Config { .. } => "config",
        Command::Index { .. } => "index",
        Command::Status { .. } => "status",
        Command::ExplainIgnore { .. } => "explain-ignore",
        Command::Scan { .. } => "scan",
        Command::Validate { .. } => "validate",
        Command::Plan { action } => match action {
            PlanAction::Preview { .. } => "plan.preview",
            PlanAction::Apply { .. } => "plan.apply",
        },
        Command::Translate { action } => match action {
            TranslateAction::String { .. } => "translate.string",
            TranslateAction::Batch { .. } => "translate.batch",
            TranslateAction::Jobs { .. } => "translate.jobs",
        },
        Command::Share { action } => match action {
            ShareAction::Export { .. } => "share.export",
            ShareAction::Import { .. } => "share.import",
        },
        Command::Projects { action } => match action {
            ProjectsAction::List { .. } => "projects.list",
            ProjectsAction::Add { .. } => "projects.add",
            ProjectsAction::Remove { .. } => "projects.remove",
        },
        Command::Report { .. } => "report",
        Command::Ci { .. } => "ci",
        Command::QaRules { action } => match action {
            QaRulesAction::List { .. } => "qa-rules.list",
            QaRulesAction::AddFile { .. } => "qa-rules.add-file",
            QaRulesAction::Remove { .. } => "qa-rules.remove",
        },
        Command::Codemod { action } => match action {
            CodemodAction::Preview { .. } => "codemod.preview",
            CodemodAction::Apply { .. } => "codemod.apply",
        },
        Command::Memory { action } => match action {
            MemoryAction::List { .. } => "memory.list",
            MemoryAction::Search { .. } => "memory.search",
            MemoryAction::Add { .. } => "memory.add",
        },
        Command::Rollback { .. } => "rollback",
        Command::Resources { .. } => "resources",
    }
}

fn exit_code(error: &AppError) -> u8 {
    match error {
        AppError::ConfigMissing(_)
        | AppError::ConfigExists(_)
        | AppError::RootMissing(_)
        | AppError::InvalidScope(_)
        | AppError::Domain(_) => EXIT_CONFIG,
        _ => EXIT_RUNTIME,
    }
}

fn run(cli: Cli) -> Result<u8, AppError> {
    let root = &cli.root;
    match cli.command {
        Command::Init {
            source_locale,
            target_locales,
            force,
        } => {
            let defaults = InitOptions::default();
            let options = InitOptions {
                source_locale: match source_locale {
                    Some(value) => value.parse()?,
                    None => defaults.source_locale,
                },
                target_locales: if target_locales.is_empty() {
                    defaults.target_locales
                } else {
                    parse_locales(&target_locales)?
                },
                force,
            };
            let context = init_project(root, options)?;
            println!("Projet initialisé : {}", context.root.display());
            println!(
                "locales : {} → {}",
                context.config.source_locale,
                join_locales(&context.config)
            );
            println!("configuration : .localize/config.json");
            Ok(0)
        }
        Command::Config { json, action } => {
            let context = match action {
                Some(ConfigAction::Set { key, value }) => {
                    update_config(root, parse_patch(&key, &value)?)?
                }
                None => open_project(root)?,
            };
            if json {
                print_json("config", &context.config);
            } else {
                println!("source_locale : {}", context.config.source_locale);
                println!("target_locales : {}", join_locales(&context.config));
                println!(
                    "forced_includes : {}",
                    context.config.forced_includes.join(", ")
                );
                println!("excludes : {}", context.config.excludes.join(", "));
                println!("max_file_size : {}", context.config.max_file_size);
            }
            Ok(0)
        }
        Command::Index { full, paths, json } => {
            let report = run_index(root, RunIndexOptions { full, scope: paths })?;
            if json {
                print_json("index", &report);
                return Ok(0);
            }
            println!(
                "Indexation {} en {} ms",
                if report.full {
                    "complète"
                } else {
                    "incrémentale"
                },
                report.duration_ms
            );
            println!("fichiers vus       : {}", report.summary.files_seen);
            println!("indexés            : {}", report.summary.files_indexed);
            println!("inchangés          : {}", report.summary.files_unchanged);
            println!("supprimés          : {}", report.summary.files_removed);
            println!("ignorés            : {}", report.summary.files_ignored);
            println!("inclusions forcées : {}", report.summary.files_forced);
            for entry in &report.ignored {
                let reason = entry
                    .reason
                    .as_ref()
                    .map(|reason| reason.message())
                    .unwrap_or_else(|| "raison inconnue".into());
                println!("  ignoré  {} — {reason}", entry.path);
            }
            Ok(0)
        }
        Command::Status { json } => {
            let status = project_status(root)?;
            if json {
                print_json("status", &status);
                return Ok(0);
            }
            println!("projet : {}", status.project.root_path.display());
            println!("id : {}", status.project.id);
            println!(
                "locales : {} → {}",
                status.source_locale,
                status
                    .target_locales
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            println!("fichiers indexés : {}", status.file_count);
            println!(
                "graphe : {} nœuds, {} arêtes",
                status.graph_nodes, status.graph_edges
            );
            print_last_run(&status);
            Ok(0)
        }
        Command::ExplainIgnore { path, json } => {
            let entry = explain_ignore(root, &path)?;
            if json {
                print_json("explain-ignore", &entry);
                return Ok(0);
            }
            if entry.is_included() {
                println!("{} : inclus", entry.path);
            } else {
                let reason = entry
                    .reason
                    .as_ref()
                    .map(|reason| reason.message())
                    .unwrap_or_else(|| "raison inconnue".into());
                println!("{} : ignoré — {reason}", entry.path);
            }
            Ok(0)
        }
        Command::Scan { json } => {
            let report = scan_report(root)?;
            if json {
                print_json("scan", &report);
                return Ok(0);
            }
            print_coverage(&report);
            Ok(0)
        }
        Command::Validate { json } => {
            let issues = validate_project(root)?;
            if json {
                print_json("validate", &issues);
            } else {
                print_issues(&issues);
            }
            Ok(if issues.is_empty() { 0 } else { EXIT_ISSUES })
        }
        Command::Plan { action } => match action {
            PlanAction::Preview {
                file,
                key,
                value,
                json,
            } => {
                let plan = preview_change(root, &file, &key, &value)?;
                if json {
                    print_json("plan.preview", &plan);
                } else {
                    println!("{}", plan.diff);
                    println!("hash attendu : {}", plan.precondition_hash);
                }
                Ok(0)
            }
            PlanAction::Apply {
                file,
                key,
                value,
                hash,
                json,
            } => {
                let result = apply_change(root, &file, &key, &value, &hash)?;
                if json {
                    print_json("plan.apply", &result);
                } else {
                    println!("appliqué : {}", file.display());
                    println!("sauvegarde : {}", result.backup_path);
                }
                Ok(0)
            }
        },
        Command::Share { action } => match action {
            ShareAction::Export { file, json } => {
                let bundle = export_share(root, &file)?;
                if json {
                    print_json("share.export", &bundle);
                } else {
                    println!(
                        "exporté : {} termes, {} traductions",
                        bundle.glossary.len(),
                        bundle.memory.len()
                    );
                }
                Ok(0)
            }
            ShareAction::Import { file, json } => {
                let stats = import_share(root, &file)?;
                if json {
                    print_json("share.import", &stats);
                } else {
                    println!(
                        "importé : {} termes, {} traductions",
                        stats.glossary, stats.memory
                    );
                }
                Ok(0)
            }
        },
        Command::Projects { action } => match action {
            ProjectsAction::List { json } => {
                let projects = workspace_projects()?.projects;
                if json {
                    print_json("projects.list", &projects);
                } else {
                    for project in projects {
                        println!("{} · {}", project.name, project.root);
                    }
                }
                Ok(0)
            }
            ProjectsAction::Add { path, json } => {
                let workspace = workspace_add(&path)?;
                if json {
                    print_json("projects.add", &workspace.projects);
                } else {
                    println!("{} projets enregistrés", workspace.projects.len());
                }
                Ok(0)
            }
            ProjectsAction::Remove { path, json } => {
                let workspace = workspace_remove(&path)?;
                if json {
                    print_json("projects.remove", &workspace.projects);
                } else {
                    println!("{} projets enregistrés", workspace.projects.len());
                }
                Ok(0)
            }
        },
        Command::Report { workspace, json } => {
            if workspace {
                let report = workspace_report()?;
                if json {
                    print_json("report.workspace", &report);
                } else {
                    for project in &report.projects {
                        println!(
                            "{} · {} fichiers · {} clés · {} erreurs · {} avertissements",
                            project.name,
                            project.file_count,
                            project.resource_keys,
                            project.errors,
                            project.warnings
                        );
                    }
                }
            } else {
                let report = project_report(root)?;
                if json {
                    print_json("report", &report);
                } else {
                    println!("{}", report.root);
                    println!("fichiers : {}", report.file_count);
                    println!("clés de ressources : {}", report.resource_keys);
                    println!("usages manquants : {}", report.missing_usages);
                    println!("textes en dur : {}", report.hardcoded);
                    println!(
                        "QA : {} erreurs, {} avertissements",
                        report.errors, report.warnings
                    );
                    println!("mémoire : {} entrées", report.memory_entries);
                }
            }
            Ok(0)
        }
        Command::Ci { full, json } => {
            let index = run_index(
                root,
                RunIndexOptions {
                    full,
                    scope: Vec::new(),
                },
            )?;
            let issues = validate_project(root)?;
            let errors = issues
                .iter()
                .filter(|issue| issue.severity == Severity::Error)
                .count();
            let warnings = issues
                .iter()
                .filter(|issue| issue.severity == Severity::Warning)
                .count();
            if json {
                print_json(
                    "ci",
                    &serde_json::json!({
                        "index": index.summary,
                        "issues": issues.len(),
                        "errors": errors,
                        "warnings": warnings,
                    }),
                );
            } else {
                println!(
                    "CI : {} fichiers indexés, {} erreurs, {} avertissements",
                    index.summary.files_indexed, errors, warnings
                );
            }
            Ok(if issues.is_empty() { 0 } else { EXIT_ISSUES })
        }
        Command::QaRules { action } => match action {
            QaRulesAction::List { json } => {
                let rules = qa_rules(root)?;
                if json {
                    print_json("qa-rules.list", &rules);
                } else {
                    for rule in rules {
                        println!("{} · {:?} · {}", rule.id, rule.severity, rule.message);
                    }
                }
                Ok(0)
            }
            QaRulesAction::AddFile { file, json } => {
                let path = if file.is_absolute() {
                    file
                } else {
                    root.join(file)
                };
                let content = std::fs::read_to_string(&path).map_err(|source| AppError::Io {
                    path: path.clone(),
                    source,
                })?;
                let rules: Vec<localize_domain::CustomQaRule> = serde_json::from_str(&content)
                    .map_err(|source| AppError::Json {
                        path: path.clone(),
                        source,
                    })?;
                let mut stored = Vec::new();
                for rule in rules {
                    stored = add_qa_rule(root, rule)?;
                }
                if json {
                    print_json("qa-rules.add-file", &stored);
                } else {
                    println!("{} règles QA", stored.len());
                }
                Ok(0)
            }
            QaRulesAction::Remove { id, json } => {
                let rules = remove_qa_rule(root, &id)?;
                if json {
                    print_json("qa-rules.remove", &rules);
                } else {
                    println!("{} règles QA restantes", rules.len());
                }
                Ok(0)
            }
        },
        Command::Memory { action } => match action {
            MemoryAction::List { json } => {
                let entries = memory(root)?;
                if json {
                    print_json("memory.list", &entries);
                } else {
                    for entry in entries {
                        println!(
                            "{} → {} [{}]",
                            entry.source_text, entry.target_text, entry.target_locale
                        );
                    }
                }
                Ok(0)
            }
            MemoryAction::Search { text, locale, json } => {
                let hit = search_memory(root, &text, locale.parse::<Locale>()?)?;
                if json {
                    print_json("memory.search", &hit);
                } else if let Some(hit) = hit {
                    println!(
                        "{} ({}, {} %)",
                        hit.entry.target_text, hit.reason, hit.score
                    );
                } else {
                    println!("aucune correspondance");
                }
                Ok(0)
            }
            MemoryAction::Add {
                source,
                target,
                locale,
                key,
                provider,
                json,
            } => {
                let entries = approve_memory(
                    root,
                    &source,
                    &target,
                    locale.parse::<Locale>()?,
                    key,
                    provider,
                )?;
                if json {
                    print_json("memory.add", &entries);
                } else {
                    println!("{} entrées en mémoire", entries.len());
                }
                Ok(0)
            }
        },
        Command::Codemod { action } => match action {
            CodemodAction::Preview {
                file,
                text,
                key,
                value,
                output,
                json,
            } => {
                let plan = preview_codemod(root, &file.to_string_lossy(), &text, &key, &value)?;
                if let Some(output) = output {
                    let rendered = serde_json::to_vec_pretty(&plan).map_err(|source| {
                        AppError::Json {
                            path: output.clone(),
                            source,
                        }
                    })?;
                    std::fs::write(&output, rendered).map_err(|source| AppError::Io {
                        path: output.clone(),
                        source,
                    })?;
                }
                if json {
                    print_json("codemod.preview", &plan);
                } else {
                    for edit in &plan.edits {
                        println!("{}", edit.diff);
                    }
                }
                Ok(0)
            }
            CodemodAction::Apply { plan, json } => {
                let content = std::fs::read(&plan).map_err(|source| AppError::Io {
                    path: plan.clone(),
                    source,
                })?;
                let plan: localize_application::CodemodPlan =
                    serde_json::from_slice(&content).map_err(|source| AppError::Json {
                        path: plan.clone(),
                        source,
                    })?;
                let result = apply_codemod(root, &plan)?;
                if json {
                    print_json("codemod.apply", &result);
                } else {
                    println!("codemod appliqué : {} fichiers sauvegardés", result.backups.len());
                }
                Ok(0)
            }
        },
        Command::Translate { action } => match action {
            TranslateAction::String {
                provider,
                locale,
                key,
                text,
                context,
                json,
            } => {
                let locale = locale.parse::<Locale>()?;
                let suggestion = translate_string(root, &provider, locale, key, text, context)?;
                if json {
                    print_json("translate.string", &suggestion);
                } else {
                    println!("{}", suggestion.suggestion);
                    if !suggestion.valid {
                        println!("contrôles : {}", suggestion.issues.join(" · "));
                    }
                }
                Ok(0)
            }
            TranslateAction::Batch {
                provider,
                locale,
                limit,
                resume,
                queue,
                json,
            } => {
                let job = if let Some(id) = resume {
                    resume_batch(root, &id)?
                } else {
                    let provider = provider.ok_or_else(|| {
                        AppError::Domain(DomainError::InvalidConfig(
                            "--provider requis pour créer un lot".into(),
                        ))
                    })?;
                    let locale = locale.ok_or_else(|| {
                        AppError::Domain(DomainError::InvalidConfig(
                            "--locale requis pour créer un lot".into(),
                        ))
                    })?;
                    let locale = locale.parse::<Locale>()?;
                    let job = start_batch(root, &provider, locale, limit)?;
                    if queue {
                        job
                    } else {
                        resume_batch(root, &job.id)?
                    }
                };
                if json {
                    print_json("translate.batch", &job);
                } else {
                    println!(
                        "job {} : {}/{} traduits, {} échecs, statut {:?}",
                        job.id,
                        job.completed(),
                        job.total(),
                        job.failed(),
                        job.status
                    );
                    for item in &job.items {
                        if let Some(error) = &item.error {
                            println!("  échec {} : {error}", item.key);
                        }
                    }
                }
                Ok(0)
            }
            TranslateAction::Jobs { json } => {
                let jobs = list_batches(root)?;
                if json {
                    print_json("translate.jobs", &jobs);
                } else {
                    for job in jobs {
                        println!(
                            "{} · {} → {} · {}/{} · {:?}",
                            job.id,
                            job.provider_id,
                            job.target_locale,
                            job.completed(),
                            job.total(),
                            job.status
                        );
                    }
                }
                Ok(0)
            }
        },
        Command::Rollback { backup, file, json } => {
            rollback_change(root, &backup, &file)?;
            if json {
                print_json(
                    "rollback",
                    &serde_json::json!({
                        "restored": true,
                        "file": file.to_string_lossy(),
                    }),
                );
            } else {
                println!("restauré : {}", file.display());
            }
            Ok(0)
        }
        Command::Resources { action } => handle_resources(root, action).map(|()| 0),
    }
}

fn print_issues(issues: &[Issue]) {
    let errors = issues
        .iter()
        .filter(|issue| issue.severity == Severity::Error)
        .count();
    let warnings = issues
        .iter()
        .filter(|issue| issue.severity == Severity::Warning)
        .count();
    let infos = issues.len() - errors - warnings;
    println!("validation : {errors} erreurs, {warnings} avertissements, {infos} infos");
    for issue in issues.iter().take(50) {
        let location = match (&issue.file, issue.line) {
            (Some(file), Some(line)) => format!("{file}:{line}"),
            (Some(file), None) => file.clone(),
            _ => "-".to_string(),
        };
        println!(
            "  {:<13} {:<20} {} — {location}",
            issue.severity.as_str(),
            issue.rule_id,
            issue.message
        );
    }
    if issues.len() > 50 {
        println!("  … et {} autres problèmes", issues.len() - 50);
    }
}

fn print_coverage(report: &localize_domain::ExtractionReport) {
    let coverage = &report.coverage;
    println!("analyse : {} ms", report.generated_at);
    println!("fichiers analysés  : {}", coverage.files_analyzed);
    println!("fichiers non lus   : {}", coverage.files_skipped);
    println!("textes en dur      : {}", coverage.hardcoded);
    println!("appels i18n        : {}", coverage.i18n_calls);
    println!(
        "usages             : {} résolus, {} manquants",
        coverage.resolved_usages, coverage.missing_usages
    );
    println!(
        "clés               : {} utilisées, {} orphelines, {} en ressources",
        coverage.keys_used, coverage.orphan_keys, coverage.resource_keys
    );
    for locale in &coverage.locales {
        println!("couverture {}      : {} clés", locale.locale, locale.keys);
    }

    let missing: Vec<_> = report
        .usages
        .iter()
        .filter(|usage| usage.status == localize_domain::UsageStatus::Missing)
        .collect();
    for usage in missing.iter().take(20) {
        println!(
            "  manquant  {} — {}:{}",
            usage.key, usage.file, usage.span.line
        );
    }
    if missing.len() > 20 {
        println!("  … et {} autres clés manquantes", missing.len() - 20);
    }

    let hardcoded: Vec<_> = report
        .candidates
        .iter()
        .filter(|candidate| candidate.kind == localize_domain::CandidateKind::HardcodedText)
        .collect();
    for candidate in hardcoded.iter().take(10) {
        println!(
            "  en dur    {} — {}:{}",
            candidate.text, candidate.file, candidate.span.line
        );
    }
    if hardcoded.len() > 10 {
        println!("  … et {} autres textes en dur", hardcoded.len() - 10);
    }

    for error in report.errors.iter().take(10) {
        println!("  erreur    {error}");
    }
    if report.errors.len() > 10 {
        println!("  … et {} autres erreurs", report.errors.len() - 10);
    }
}

fn handle_resources(root: &Path, action: ResourcesAction) -> Result<(), AppError> {
    match action {
        ResourcesAction::Export {
            file,
            output,
            force,
        } => {
            let path = resolve(root, &file)?;
            let (document, _) = ResourceDocument::from_file(&path)?;
            match output {
                None => print!("{}", document.to_json()),
                Some(output) => {
                    let target = resolve(root, &output)?;
                    if target.exists() && !force {
                        return Err(AppError::Domain(DomainError::InvalidConfig(format!(
                            "{} existe déjà (utilisez --force)",
                            target.display()
                        ))));
                    }
                    localize_resources::write_atomic_bytes(
                        &target,
                        document.to_json().as_bytes(),
                        None,
                    )?;
                    println!("exporté : {}", target.display());
                }
            }
            Ok(())
        }
        ResourcesAction::Set {
            file,
            key,
            value,
            write,
        } => {
            let path = resolve(root, &file)?;
            let (mut document, hash) = ResourceDocument::from_file(&path)?;
            let before = document.get(&key).map(ToString::to_string);
            document.set(&key, &value)?;
            println!("- {key} : {}", before.as_deref().unwrap_or("<absent>"));
            println!("+ {key} : {value}");
            if write {
                document.write_atomic(Some(&hash))?;
                println!("écrit : {}", path.display());
            } else {
                println!("aperçu seulement ; relancez avec --write pour appliquer");
            }
            Ok(())
        }
        ResourcesAction::Validate { file } => {
            let path = resolve(root, &file)?;
            let (document, _) = ResourceDocument::from_file(&path)?;
            println!(
                "fichier valide : {} ({} clés)",
                path.display(),
                document.entries().len()
            );
            Ok(())
        }
    }
}

/// Tout chemin de ressource doit rester confiné au projet.
fn resolve(root: &Path, path: &Path) -> Result<PathBuf, AppError> {
    resolve_project_file(root, path)
}

fn print_last_run(status: &StatusView) {
    match &status.last_run {
        None => println!("dernière indexation : jamais"),
        Some(run) => println!(
            "dernière indexation : {} ms ({}, terminée à {} ms)",
            run.duration_ms,
            if run.full {
                "complète"
            } else {
                "incrémentale"
            },
            run.finished_at
        ),
    }
}

/// Enveloppe stable pour les agents : `schema_version`, commande, succès, données.
fn print_json<T: serde::Serialize>(command: &str, data: &T) {
    let envelope = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "command": command,
        "ok": true,
        "data": data,
    });
    let rendered = serde_json::to_string_pretty(&envelope).expect("sortie JSON sérialisable");
    println!("{rendered}");
}

fn print_error(command: &str, error: &AppError) {
    let envelope = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "command": command,
        "ok": false,
        "error": {
            "code": error_code(error),
            "message": error.to_string(),
        },
    });
    let rendered = serde_json::to_string_pretty(&envelope).expect("sortie JSON sérialisable");
    println!("{rendered}");
}

fn error_code(error: &AppError) -> &'static str {
    match error {
        AppError::ConfigMissing(_)
        | AppError::ConfigExists(_)
        | AppError::RootMissing(_)
        | AppError::InvalidScope(_)
        | AppError::Domain(_) => "invalid_config",
        AppError::NoExtraction => "no_analysis",
        AppError::Writer(_) => "write_refused",
        _ => "runtime",
    }
}

fn join_locales(config: &ProjectConfig) -> String {
    config
        .target_locales
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_locales(values: &[String]) -> Result<Vec<Locale>, AppError> {
    values
        .iter()
        .map(|value| Locale::parse(value).map_err(AppError::from))
        .collect()
}

fn parse_patch(key: &str, value: &str) -> Result<ConfigPatch, AppError> {
    let split = || -> Vec<String> {
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string)
            .collect()
    };
    Ok(match key {
        "source-locale" => ConfigPatch {
            source_locale: Some(value.parse()?),
            ..ConfigPatch::default()
        },
        "target-locales" => ConfigPatch {
            target_locales: Some(parse_locales(&split())?),
            ..ConfigPatch::default()
        },
        "forced-includes" => ConfigPatch {
            forced_includes: Some(split()),
            ..ConfigPatch::default()
        },
        "excludes" => ConfigPatch {
            excludes: Some(split()),
            ..ConfigPatch::default()
        },
        "max-file-size" => ConfigPatch {
            max_file_size: Some(value.parse().map_err(|_| {
                localize_application::AppError::Domain(localize_domain::DomainError::InvalidConfig(
                    format!("max-file-size invalide : {value}"),
                ))
            })?),
            ..ConfigPatch::default()
        },
        _ => {
            return Err(AppError::Domain(
                localize_domain::DomainError::InvalidConfig(format!(
                    "clé inconnue : {key} (attendu : source-locale, target-locales, \
                     forced-includes, excludes, max-file-size)"
                )),
            ))
        }
    })
}
