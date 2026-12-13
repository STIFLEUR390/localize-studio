//! Profil produit et glossaire, stockés dans `.localize/` et fondés sur des
//! preuves lisibles par l'utilisateur.

mod error;
mod profile;

pub use error::ContextError;
pub use profile::{build_profile, load_profile, save_profile, PROFILE_PATH};
