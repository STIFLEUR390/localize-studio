use std::sync::OnceLock;

use localize_domain::{CandidateKind, KeyUsage, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, literals, prefix_window, span};
use crate::ExtractionOutput;

static DART_CALL: OnceLock<Regex> = OnceLock::new();
static DART_SUFFIX: OnceLock<Regex> = OnceLock::new();
static DART_ACCESSOR: OnceLock<Regex> = OnceLock::new();
static DART_L10N: OnceLock<Regex> = OnceLock::new();

fn call_regex() -> &'static Regex {
    DART_CALL
        .get_or_init(|| Regex::new(r"(?P<call>tr|translate)\s*\(\s*$").expect("regex Dart valide"))
}

fn suffix_regex() -> &'static Regex {
    DART_SUFFIX
        .get_or_init(|| Regex::new(r"^\s*\.tr\s*\(\s*\)").expect("regex suffixe Dart valide"))
}

fn accessor_regex() -> &'static Regex {
    DART_ACCESSOR.get_or_init(|| {
        Regex::new(
            r"(?P<base>AppLocalizations|S)\.of\([^)]{0,120}\)!?\.(?P<key>[A-Za-z_][A-Za-z0-9_]*)",
        )
        .expect("regex accesseur Dart valide")
    })
}

fn l10n_regex() -> &'static Regex {
    DART_L10N.get_or_init(|| {
        Regex::new(r"\b(?:context\.l10n|l10n)\.(?P<key>[A-Za-z_][A-Za-z0-9_]*)")
            .expect("regex l10n Dart valide")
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
        let suffix = &content[literal.end..];
        let call = call_regex()
            .captures(&prefix)
            .and_then(|captures| captures.name("call"))
            .map(|matched| matched.as_str().to_string())
            .or_else(|| suffix_regex().is_match(suffix).then(|| ".tr".to_string()));
        let Some(call) = call else {
            continue;
        };
        let span = span(content, &starts, literal.start, literal.end);
        output.candidates.push(StringCandidate {
            file: rel.to_string(),
            text: literal.value.clone(),
            kind: CandidateKind::I18nCall,
            confidence: 80,
            span: span.clone(),
        });
        output.usages.push(KeyUsage {
            key: literal.value,
            call,
            file: rel.to_string(),
            span,
        });
    }

    for regex in [accessor_regex(), l10n_regex()] {
        for captures in regex.captures_iter(content) {
            let Some(key) = captures.name("key") else {
                continue;
            };
            let text = key.as_str().to_string();
            if output
                .usages
                .iter()
                .any(|usage| usage.key == text && usage.span.start == key.start() as u32)
            {
                continue;
            }
            let span = span(content, &starts, key.start(), key.end());
            output.candidates.push(StringCandidate {
                file: rel.to_string(),
                text: text.clone(),
                kind: CandidateKind::I18nCall,
                confidence: 70,
                span: span.clone(),
            });
            output.usages.push(KeyUsage {
                key: text,
                call: "localizations".into(),
                file: rel.to_string(),
                span,
            });
        }
    }
    output.usages.sort_by_key(|usage| usage.span.start);
    output
        .candidates
        .sort_by_key(|candidate| candidate.span.start);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(source: &str) -> Vec<String> {
        extract("lib/main.dart", source)
            .usages
            .into_iter()
            .map(|usage| usage.key)
            .collect()
    }

    #[test]
    fn detects_generated_accessors_and_tr_calls() {
        let source = r#"
Widget build(BuildContext context) {
  return Column(children: [
    Text(AppLocalizations.of(context)!.title),
    Text(context.l10n.save),
    Text('hello'.tr()),
    Text(tr('common.cancel')),
    Text('not a key'),
  ]);
}
"#;
        assert_eq!(
            keys(source),
            vec!["title", "save", "hello", "common.cancel"]
        );
    }
}
