use serde::{Deserialize, Serialize};

use crate::inventory::InventoryEntry;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexSummary {
    pub files_seen: u64,
    pub files_indexed: u64,
    pub files_unchanged: u64,
    pub files_removed: u64,
    pub files_ignored: u64,
    pub files_forced: u64,
}

/// Résultat d'une exécution d'indexation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexReport {
    pub project_id: String,
    pub started_at: i64,
    pub finished_at: i64,
    pub duration_ms: u64,
    pub full: bool,
    /// Sous-chemins indexés, relatifs à la racine. Vide = projet complet.
    pub scope: Vec<String>,
    pub summary: IndexSummary,
    /// Chemins ignorés avec leur raison, toujours exposés.
    pub ignored: Vec<InventoryEntry>,
}
