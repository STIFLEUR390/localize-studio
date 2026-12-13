//! Graphe de localisation : relations ciblées code ↔ fichiers ↔ ressources.
//!
//! La phase 1 ne stocke que la containment projet → fichiers ; les nœuds de
//! symboles, chaînes et clés arrivent avec les extracteurs.

use std::fmt;

use localize_domain::ProjectId;
use serde::{Deserialize, Serialize};

mod repository;

pub use repository::GraphRepository;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Project,
    File,
    Symbol,
    StringCandidate,
    TranslationKey,
    Resource,
    Locale,
}

impl NodeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::File => "file",
            Self::Symbol => "symbol",
            Self::StringCandidate => "string_candidate",
            Self::TranslationKey => "translation_key",
            Self::Resource => "resource",
            Self::Locale => "locale",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "project" => Self::Project,
            "file" => Self::File,
            "symbol" => Self::Symbol,
            "string_candidate" => Self::StringCandidate,
            "translation_key" => Self::TranslationKey,
            "resource" => Self::Resource,
            "locale" => Self::Locale,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    /// Le projet contient le fichier.
    Contains,
    Declares,
    Uses,
    ResolvesTo,
}

impl EdgeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Declares => "declares",
            Self::Uses => "uses",
            Self::ResolvesTo => "resolves_to",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "contains" => Self::Contains,
            "declares" => Self::Declares,
            "uses" => Self::Uses,
            "resolves_to" => Self::ResolvesTo,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: i64,
    pub project_id: ProjectId,
    pub kind: NodeKind,
    pub ref_id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: i64,
    pub source_id: i64,
    pub target_id: i64,
    pub kind: EdgeKind,
}

impl fmt::Display for NodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
