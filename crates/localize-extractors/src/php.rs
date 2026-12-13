use std::sync::OnceLock;

use localize_domain::{CandidateKind, KeyUsage, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, literals, prefix_window, span};
use crate::ExtractionOutput;

/// Appels i18n PHP/Laravel/Blade reconnus.
static PHP_CALL: OnceLock<Regex> = OnceLock::new();

fn call_regex() -> &'static Regex {
    PHP_CALL.get_or_init(|| {
        Regex::new(r"(?P<call>Lang::get|trans_choice|@lang|trans|gettext|_e|__)\s*\(\s*$")
            .expect("regex PHP valide")
    })
}

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let starts = line_starts(content);
    let mut output = ExtractionOutput::default();

    for literal in literals(content, 0..content.len()) {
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
            confidence: 85,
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

    fn keys(source: &str) -> Vec<String> {
        extract("app/Http/Controller.php", source)
            .usages
            .into_iter()
            .map(|usage| usage.key)
            .collect()
    }

    #[test]
    fn detects_laravel_and_gettext_calls() {
        let source = r#"<?php
__('messages.welcome');
trans('messages.save');
@lang('auth.failed');
Lang::get('menu.home');
trans_choice('mail.items', 3);
gettext('Hello');
_e('footer.legal');
"#;
        assert_eq!(
            keys(source),
            vec![
                "messages.welcome",
                "messages.save",
                "auth.failed",
                "menu.home",
                "mail.items",
                "Hello",
                "footer.legal"
            ]
        );
    }

    #[test]
    fn ignores_comments_and_unrelated_strings() {
        let source = r#"<?php
// __('commented')
/* __('blocked') */
$label = 'not a key';
"#;
        assert!(keys(source).is_empty());
    }

    #[test]
    fn keeps_positions() {
        let output = extract("app.php", "<?php\n__('a.b');");
        assert_eq!(output.usages[0].span.line, 2);
        assert_eq!(output.candidates[0].kind, CandidateKind::I18nCall);
    }
}
