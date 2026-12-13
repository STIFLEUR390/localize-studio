use std::ops::Range;
use std::sync::OnceLock;

use localize_domain::{CandidateKind, KeyUsage, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, literals, prefix_window, span};
use crate::ExtractionOutput;

/// Fonctions i18n reconnues, suivies immédiatement de `(`.
static I18N_CALL: OnceLock<Regex> = OnceLock::new();

fn call_regex() -> &'static Regex {
    I18N_CALL.get_or_init(|| {
        Regex::new(r"(?P<call>\$tc|\$te|\$t|i18n\.tc|i18n\.t|translate|\bt)\s*\(\s*$")
            .expect("regex i18n valide")
    })
}

pub(crate) fn extract(rel: &str, content: &str, range: Range<usize>) -> ExtractionOutput {
    let starts = line_starts(content);
    let mut output = ExtractionOutput::default();

    for literal in literals(content, range) {
        if literal.dynamic || literal.value.trim().is_empty() {
            continue;
        }
        let prefix = prefix_window(content, literal.start, 80);
        let Some(call) = call_regex()
            .captures(&prefix)
            .and_then(|captures| captures.name("call"))
            .map(|matched| matched.as_str().to_string())
        else {
            continue;
        };
        let span = span(content, &starts, literal.start, literal.end);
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
    output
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
        assert!(output.candidates.is_empty());
    }

    #[test]
    fn keeps_positions_of_the_key_literal() {
        let output = extract("const title = t('home.title');");
        let span = &output.usages[0].span;
        assert_eq!(span.line, 1);
        assert_eq!(span.column, 17);
    }
}
