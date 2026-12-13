use std::ops::Range;
use std::sync::OnceLock;

use localize_domain::{CandidateKind, KeyUsage, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, literals, prefix_window, span};
use crate::ExtractionOutput;

/// Fonctions i18n reconnues, suivies immédiatement de `(`.
static I18N_CALL: OnceLock<Regex> = OnceLock::new();
static SKIP_CONTEXT: OnceLock<Regex> = OnceLock::new();

fn call_regex() -> &'static Regex {
    I18N_CALL.get_or_init(|| {
        Regex::new(r"(?P<call>\$tc|\$te|\$t|i18n\.global\.tc|i18n\.global\.t|i18n\.tc|i18n\.t|translate|\bt)\s*\(\s*$")
            .expect("regex i18n valide")
    })
}

/// Contextes où une chaîne n'est pas du texte traduisible : modules, attributs
/// techniques, console.
fn skip_regex() -> &'static Regex {
    SKIP_CONTEXT.get_or_init(|| {
        Regex::new(
            r"(?:\bfrom|\bimport|\brequire\s*\(|\bexport\s*\*?)\s*$|\bconsole\.(?:log|warn|error)\s*\(\s*$|(?:\bclass(?:Name)?|\bid|\bstyle|\bhref|\bsrc|\bto|\bkey)\s*=\s*\{?\s*$",
        )
        .expect("regex de contexte valide")
    })
}

pub(crate) fn extract(rel: &str, content: &str, range: Range<usize>) -> ExtractionOutput {
    run(rel, content, range, true)
}

/// Pour les templates Vue : seuls les appels i18n, pas les littéraux isolés.
pub(crate) fn extract_i18n_only(rel: &str, content: &str, range: Range<usize>) -> ExtractionOutput {
    run(rel, content, range, false)
}

fn run(rel: &str, content: &str, range: Range<usize>, hardcoded: bool) -> ExtractionOutput {
    let starts = line_starts(content);
    let mut output = ExtractionOutput::default();

    for literal in literals(content, range) {
        let prefix = prefix_window(content, literal.start, 80);
        let call = call_regex()
            .captures(&prefix)
            .and_then(|captures| captures.name("call"))
            .map(|matched| matched.as_str().to_string());
        let span = span(content, &starts, literal.start, literal.end);

        match call {
            Some(call) => {
                if literal.dynamic {
                    output.candidates.push(StringCandidate {
                        file: rel.to_string(),
                        text: literal.value,
                        kind: CandidateKind::DynamicKey,
                        confidence: 50,
                        span,
                    });
                } else if !literal.value.trim().is_empty() {
                    output.candidates.push(StringCandidate {
                        file: rel.to_string(),
                        text: literal.value.clone(),
                        kind: CandidateKind::I18nCall,
                        confidence: 90,
                        span: span.clone(),
                    });
                    output.usages.push(KeyUsage {
                        key: literal.value,
                        call,
                        file: rel.to_string(),
                        span,
                    });
                }
            }
            None if hardcoded
                && !literal.dynamic
                && is_translatable(&literal.value)
                && !skip_regex().is_match(&prefix) =>
            {
                output.candidates.push(StringCandidate {
                    file: rel.to_string(),
                    text: literal.value,
                    kind: CandidateKind::HardcodedText,
                    confidence: 40,
                    span,
                });
            }
            None => {}
        }
    }
    output
}

/// Heuristique conservatrice : texte assez long, avec des lettres, hors URL,
/// chemin, alias d'import, couleur ou constante technique.
fn is_translatable(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.chars().count() < 3 || trimmed.chars().count() > 240 {
        return false;
    }
    if !trimmed.chars().any(char::is_alphabetic) {
        return false;
    }
    let technical = [
        "http://", "https://", "//", "./", "../", "/", "@", "data:", "mailto:", "#",
    ];
    if technical.iter().any(|prefix| trimmed.starts_with(prefix)) {
        return false;
    }
    let technical_values = ["use strict", "use client", "use server"];
    if technical_values.contains(&trimmed) {
        return false;
    }
    // Constantes techniques : MAJUSCULES avec séparateurs.
    let looks_constant = trimmed
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.'));
    !looks_constant
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extract(source: &str) -> ExtractionOutput {
        super::extract("src/app.ts", source, 0..source.len())
    }

    #[test]
    fn detects_common_i18n_calls() {
        let output = extract(
            r#"
            t('home.title');
            i18n.t("menu.open");
            this.$t('profile.name');
            $t('footer.legal');
            translate('common.save');
            "#,
        );
        let keys: Vec<&str> = output
            .usages
            .iter()
            .map(|usage| usage.key.as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "home.title",
                "menu.open",
                "profile.name",
                "footer.legal",
                "common.save"
            ]
        );
        assert_eq!(output.candidates.len(), 5);
        assert!(output
            .candidates
            .iter()
            .all(|candidate| candidate.kind == CandidateKind::I18nCall));
    }

    #[test]
    fn ignores_comments_dynamic_keys_and_unrelated_strings() {
        let output = extract(
            r#"
            // t('commented')
            /* t('blocked') */
            const label = "not a key";
            t(`user.${id}`);
            "#,
        );
        assert!(output.usages.is_empty());
        assert_eq!(output.candidates.len(), 2);
        assert!(output
            .candidates
            .iter()
            .any(|candidate| candidate.kind == CandidateKind::DynamicKey));
        assert!(output
            .candidates
            .iter()
            .any(|candidate| candidate.kind == CandidateKind::HardcodedText));
    }

    #[test]
    fn keeps_positions_of_the_key_literal() {
        let output = extract("const title = t('home.title');");
        let span = &output.usages[0].span;
        assert_eq!(span.line, 1);
        assert_eq!(span.column, 17);
    }

    #[test]
    fn detects_hardcoded_text_but_skips_technical_strings() {
        let output = extract(
            r#"
            import { t } from "./i18n";
            const url = "https://example.com";
            const mode = "GET";
            const title = "Welcome to the app";
            element.className = "card";
            console.log("debug message");
            fetch("/api/users");
            "#,
        );
        let hardcoded: Vec<&str> = output
            .candidates
            .iter()
            .filter(|candidate| candidate.kind == CandidateKind::HardcodedText)
            .map(|candidate| candidate.text.as_str())
            .collect();
        assert_eq!(hardcoded, vec!["Welcome to the app"]);
    }

    #[test]
    fn i18n_only_mode_skips_hardcoded_literals() {
        let source = "const x = 'Welcome'; t('home.title')";
        let output = super::extract_i18n_only("App.vue", source, 0..source.len());
        assert_eq!(output.candidates.len(), 1);
        assert_eq!(output.candidates[0].kind, CandidateKind::I18nCall);
    }
}
