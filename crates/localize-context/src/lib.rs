//! Profil produit et glossaire, stockés dans `.localize/` et fondés sur des
//! preuves lisibles par l'utilisateur.

mod error;
mod glossary;
mod memory;
mod profile;

pub use error::ContextError;
pub use glossary::{load_glossary, remove_term, save_glossary, upsert_term, GLOSSARY_PATH};
pub use memory::{add_entry, load_memory, save_memory, search as search_memory, MEMORY_PATH};
pub use profile::{build_profile, load_profile, save_profile, PROFILE_PATH};
