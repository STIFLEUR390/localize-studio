use serde::{Deserialize, Serialize};

/// Pourquoi un chemin n'est pas analysé. « Ignoré » n'est jamais silencieux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExclusionReason {
    GitIgnore { pattern: String },
    LocalizeIgnore { pattern: String },
    ConfigExclude { pattern: String },
    ForcedInclude { pattern: String },
    DefaultDirectory { name: String },
    SecretFile,
    BinaryFile,
    TooLarge { size: u64, limit: u64 },
    SymbolicLink,
    SpecialFile,
    OutsideRoot,
}

impl ExclusionReason {
    /// Message humain stable, réutilisé par le CLI et l'UI.
    pub fn message(&self) -> String {
        match self {
            Self::GitIgnore { pattern } => format!("exclu par .gitignore ({pattern})"),
            Self::LocalizeIgnore { pattern } => {
                format!("exclu par .localizeignore ({pattern})")
            }
            Self::ConfigExclude { pattern } => {
                format!("exclu par la configuration ({pattern})")
            }
            Self::ForcedInclude { pattern } => {
                format!("inclus de force par la configuration ({pattern})")
            }
            Self::DefaultDirectory { name } => format!("répertoire technique ignoré ({name})"),
            Self::SecretFile => "fichier de secret détecté, jamais indexé".into(),
            Self::BinaryFile => "fichier binaire détecté".into(),
            Self::TooLarge { size, limit } => {
                format!("fichier trop volumineux ({size} octets > {limit})")
            }
            Self::SymbolicLink => "lien symbolique non suivi".into(),
            Self::SpecialFile => "fichier spécial non analysable".into(),
            Self::OutsideRoot => "chemin hors de la racine du projet".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryStatus {
    Included,
    ForcedInclude,
    Ignored,
}

/// Verdict du walker pour un chemin, avec sa raison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryEntry {
    pub path: String,
    pub is_dir: bool,
    pub status: EntryStatus,
    pub reason: Option<ExclusionReason>,
}

impl InventoryEntry {
    pub fn is_included(&self) -> bool {
        matches!(
            self.status,
            EntryStatus::Included | EntryStatus::ForcedInclude
        )
    }
}

/// Rapport complet d'inventaire : chaque chemin rencontré et son statut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryReport {
    pub root: String,
    pub entries: Vec<InventoryEntry>,
}

impl InventoryReport {
    pub fn included(&self) -> impl Iterator<Item = &InventoryEntry> {
        self.entries.iter().filter(|entry| entry.is_included())
    }

    pub fn included_count(&self) -> usize {
        self.included().count()
    }

    pub fn ignored_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.status == EntryStatus::Ignored)
            .count()
    }
}
