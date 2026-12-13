use std::sync::OnceLock;

use localize_domain::{CandidateKind, KeyUsage, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, literals, prefix_window, span};
use crate::ExtractionOutput;

static GO_CALL: OnceLock<Regex> = OnceLock::new();

fn call_regex() -> &'static Regex {
    GO_CALL.get_or_init(|| {
        Regex::new(r"(?P<call>i18n\.T|gettext\.Get|MessageID\s*:|\.T|\bT|Localize)\s*\(\s*$|(?P<field>MessageID)\s*:\s*$")
            .expect("regex Go valide")
    })
}

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let starts = line_starts(content);
    let mut output = ExtractionOutput::default();
    for literal in literals(content, 0..content.len()) {
        if literal.dynamic || literal.value.trim().is_empty() {
            continue;
        }
        let prefix = prefix_window(content, literal.start, 100);
        let Some(call) = call_regex().captures(&prefix).and_then(|captures| {
            captures
                .name("call")
                .or_else(|| captures.name("field"))
                .map(|matched| matched.as_str().trim_end_matches(':').trim().to_string())
        }) else {
            continue;
        };
        let span = span(content, &starts, literal.start, literal.end);
        output.candidates.push(StringCandidate {
            file: rel.to_string(),
            text: literal.value.clone(),
            kind: CandidateKind::I18nCall,
            confidence: 75,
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
        extract("main.go", source)
            .usages
            .into_iter()
            .map(|usage| usage.key)
            .collect()
    }

    #[test]
    fn detects_go_translation_calls_and_message_ids() {
        let source = r#"
package main

func main() {
    i18n.T("home.title")
    T("actions.save")
    localizer.MustLocalize(&i18n.LocalizeConfig{MessageID: "menu.home"})
    // T("commented")
    _ = "not a key"
}
"#;
        assert_eq!(
            keys(source),
            vec!["home.title", "actions.save", "menu.home"]
        );
    }
}
