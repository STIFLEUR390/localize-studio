//! Construction des prompts et validation déterministe des suggestions.

mod destination;
mod prompt;
mod validate;

pub use destination::suggest_destination;
pub use prompt::build_prompt;
pub use validate::validate_suggestion;
