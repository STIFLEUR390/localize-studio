//! Providers IA OpenAI-compatibles, configurés explicitement.
//!
//! Aucune requête n'est faite sans configuration et clé explicites. Le secret
//! n'est jamais stocké : seule la variable d'environnement est référencée.

mod error;
mod http;
mod store;

pub use error::ProviderError;
pub use http::{HttpProvider, Provider};
pub use store::{load_providers, remove_provider, save_providers, upsert_provider, PROVIDERS_PATH};
