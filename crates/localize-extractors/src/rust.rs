use std::sync::OnceLock;

use localize_domain::{CandidateKind, KeyUsage, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, prefix_window, span, Literal};
use crate::ExtractionOutput;

static RUST_CALL: OnceLock<Regex> = OnceLock::new();

fn call_regex() -> &'static Regex {
    RUST_CALL.get_or_init(|| {
        Regex::new(r"(?P<call>i18n!|translate!|tr!|t!|fl!|gettext)\s*\(\s*$")
            .expect("regex Rust valide")
    })
}

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let starts = line_starts(content);
    let mut output = ExtractionOutput::default();
    for literal in literals_rust(content) {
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
    output
}

/// Scanner Rust : commentaires, chaînes, raw strings et lifetimes/char.
fn literals_rust(content: &str) -> Vec<Literal> {
    let bytes = content.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'/' if bytes.get(index + 1) == Some(&b'/') => {
                index = bytes[index..]
                    .iter()
                    .position(|byte| *byte == b'\n')
                    .map(|offset| index + offset + 1)
                    .unwrap_or(bytes.len());
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                index = bytes[index + 2..]
                    .windows(2)
                    .position(|pair| pair == b"*/")
                    .map(|offset| index + 2 + offset + 2)
                    .unwrap_or(bytes.len());
            }
            b'r' if is_raw_string_start(bytes, index) => {
                index = skip_raw_string(bytes, index);
            }
            b'\'' => {
                index = skip_char_or_lifetime(bytes, index);
            }
            b'"' => {
                let (literal, next) = quoted(content, index);
                found.push(literal);
                index = next;
            }
            _ => index += 1,
        }
    }
    found
}

fn is_raw_string_start(bytes: &[u8], index: usize) -> bool {
    let mut cursor = index + 1;
    while bytes.get(cursor) == Some(&b'#') {
        cursor += 1;
    }
    bytes.get(cursor) == Some(&b'"')
}

fn skip_raw_string(bytes: &[u8], index: usize) -> usize {
    let mut cursor = index + 1;
    let mut hashes = 0;
    while bytes.get(cursor) == Some(&b'#') {
        hashes += 1;
        cursor += 1;
    }
    cursor += 1; // guillemet ouvrant
    while cursor < bytes.len() {
        if bytes[cursor] == b'"' {
            let end = cursor + 1 + hashes;
            if end <= bytes.len() && bytes[cursor + 1..end].iter().all(|byte| *byte == b'#') {
                return end;
            }
        }
        cursor += 1;
    }
    bytes.len()
}

fn skip_char_or_lifetime(bytes: &[u8], index: usize) -> usize {
    let mut cursor = index + 1;
    if bytes.get(cursor) == Some(&b'\\') {
        cursor += 2;
    } else {
        // avance d'un caractère UTF-8
        cursor += 1;
        while cursor < bytes.len() && (bytes[cursor] & 0b1100_0000) == 0b1000_0000 {
            cursor += 1;
        }
    }
    if bytes.get(cursor) == Some(&b'\'') {
        return cursor + 1;
    }
    // Lifetime : identifiant, jamais une chaîne.
    let mut end = index + 1;
    while bytes
        .get(end)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
    {
        end += 1;
    }
    end
}

fn quoted(content: &str, start: usize) -> (Literal, usize) {
    let bytes = content.as_bytes();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'"' => {
                return (
                    Literal {
                        value: content[start + 1..index].to_string(),
                        start,
                        end: index + 1,
                        dynamic: false,
                    },
                    index + 1,
                );
            }
            _ => index += 1,
        }
    }
    (
        Literal {
            value: content[start + 1..].to_string(),
            start,
            end: content.len(),
            dynamic: false,
        },
        content.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(source: &str) -> Vec<String> {
        extract("src/main.rs", source)
            .usages
            .into_iter()
            .map(|usage| usage.key)
            .collect()
    }

    #[test]
    fn detects_rust_i18n_macros() {
        let source = r#"
fn main() {
    let title = t!("home.title");
    let save = tr!("actions.save");
    println!("{}", i18n!("menu.home"));
    // t!("commented")
    let other = "pas une clé";
}
"#;
        assert_eq!(
            keys(source),
            vec!["home.title", "actions.save", "menu.home"]
        );
    }

    #[test]
    fn survives_lifetimes_and_raw_strings() {
        let source = r##"
fn pick<'a>(value: &'a str) -> &'a str { value }
fn run() { let key = t!("real.key"); }
const RAW: &str = r#"t!("ignored")"#;
"##;
        assert!(keys(source).contains(&"real.key".to_string()));
    }
}
