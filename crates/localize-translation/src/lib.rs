//! Construction des prompts et validation déterministe des suggestions.

mod prompt;
mod validate;

pub use prompt::build_prompt;
pub use validate::validate_suggestion;
