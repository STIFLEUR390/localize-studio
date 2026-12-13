use serde::{Deserialize, Serialize};

use crate::locale::Locale;

/// Preuve qui justifie une hypothèse du profil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    /// Fichier source ou `manual`.
    pub source: String,
    pub excerpt: String,
}

/// Profil produit fondé sur des preuves, jamais sur une invention du modèle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectProfile {
    pub summary: String,
    pub domain: String,
    pub audience: String,
    pub tone: String,
    pub evidence: Vec<Evidence>,
    /// Vrai seulement après validation humaine.
    pub confirmed: bool,
    pub updated_at: i64,
}

impl Default for ProjectProfile {
    fn default() -> Self {
        Self {
            summary: String::new(),
            domain: String::new(),
            audience: String::new(),
            tone: String::new(),
            evidence: Vec::new(),
            confirmed: false,
            updated_at: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryTerm {
    pub source_term: String,
    pub locale: Locale,
    pub preferred: String,
    pub forbidden: Vec<String>,
    pub definition: String,
    pub notes: String,
}
