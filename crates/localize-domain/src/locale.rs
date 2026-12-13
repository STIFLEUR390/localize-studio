use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::DomainError;

/// Code de langue BCP 47 simplifié (`en`, `fr`, `pt-BR`, `zh-Hant`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Locale(String);

impl Locale {
    pub fn parse(value: &str) -> Result<Self, DomainError> {
        let value = value.trim();
        let subtags: Vec<&str> = value.split(['-', '_']).collect();
        let valid = (1..=5).contains(&subtags.len())
            && subtags[0].len() == 2
            && subtags[0].chars().all(|c| c.is_ascii_alphabetic())
            && subtags[1..].iter().all(|subtag| {
                (2..=8).contains(&subtag.len())
                    && subtag.chars().all(|c| c.is_ascii_alphanumeric())
            });
        if !valid {
            return Err(DomainError::InvalidLocale(value.to_string()));
        }
        Ok(Self(value.replace('_', "-")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Locale {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_simple_and_compound_locales() {
        assert_eq!(Locale::parse("en").unwrap().as_str(), "en");
        assert_eq!(Locale::parse("pt_BR").unwrap().as_str(), "pt-BR");
        assert_eq!(Locale::parse("zh-Hant").unwrap().as_str(), "zh-Hant");
    }

    #[test]
    fn rejects_garbage() {
        for value in ["", "e", "english", "fr-", "fr--CA", "123"] {
            assert!(Locale::parse(value).is_err(), "{value} should be invalid");
        }
    }
}
