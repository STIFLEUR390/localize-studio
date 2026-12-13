//! Branche et commit dédiés autour d'un remplacement i18n.
//!
//! Le moteur d'analyse ne lance aucun processus : ces appels git vivent dans la
//! couche Tauri et n'agissent que sur le dépôt de l'utilisateur.

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Nom de la branche courante, avant création de la branche de travail.
#[derive(Debug, Clone)]
pub struct Branch {
    pub created: String,
    pub original: String,
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|error| format!("git {} : {error}", args.join(" ")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "git {} : {}",
            args.join(" "),
            stderr.trim().lines().next().unwrap_or("échec")
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Dépôt git dont la racine est exactement le projet ouvert.
pub fn is_repo(root: &Path) -> bool {
    root.join(".git").exists() && git(root, &["rev-parse", "--is-inside-work-tree"]).is_ok()
}

/// Crée et active une branche de travail `localize/i18n-<horodatage>`.
pub fn create_branch(root: &Path) -> Result<Branch, String> {
    let original = git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let created = format!("localize/i18n-{stamp}");
    git(root, &["switch", "-c", &created])?;
    Ok(Branch { created, original })
}

/// Commite uniquement les fichiers du remplacement et retourne le hash court.
pub fn commit(root: &Path, paths: &[String], message: &str) -> Result<String, String> {
    let mut add = vec!["add", "--"];
    add.extend(paths.iter().map(String::as_str));
    git(root, &add)?;
    let mut commit = vec!["commit", "-m", message, "--"];
    commit.extend(paths.iter().map(String::as_str));
    git(root, &commit)?;
    git(root, &["rev-parse", "--short", "HEAD"])
}

/// Revient sur la branche d'origine et supprime la branche de travail vide.
pub fn abort(root: &Path, branch: &Branch) {
    let _ = git(root, &["switch", &branch.original]);
    let _ = git(root, &["branch", "-D", &branch.created]);
}

/// Message de commit d'un remplacement, borné à une ligne courte.
pub fn message(text: &str, key: &str) -> String {
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > 60 {
        text = text.chars().take(57).collect::<String>() + "…";
    }
    format!("i18n: remplacer « {text} » par $t('{key}')")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_short_commit_message() {
        assert_eq!(
            message("Supprimer les doublons", "common.supprimer"),
            "i18n: remplacer « Supprimer les doublons » par $t('common.supprimer')"
        );
        let long = "a ".repeat(80);
        assert!(message(&long, "k").chars().count() < 120);
    }
}
