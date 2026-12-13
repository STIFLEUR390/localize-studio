use std::ops::Range;
use std::sync::OnceLock;

use localize_domain::{CandidateKind, StringCandidate};
use regex::Regex;

use crate::scanner::{line_starts, span};
use crate::{js, ExtractionOutput};

const TRANSLATABLE_ATTRIBUTES: &[&str] = &[
    "placeholder",
    "title",
    "alt",
    "aria-label",
    "label",
    "summary",
];

static ATTRIBUTE: OnceLock<Regex> = OnceLock::new();

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let starts = line_starts(content);
    let mut output = ExtractionOutput::default();
    for range in blocks(content, "script") {
        merge(&mut output, js::extract(rel, content, range));
    }
    for range in blocks(content, "template") {
        merge(
            &mut output,
            js::extract_i18n_only(rel, content, range.clone()),
        );
        collect_template_text(rel, content, range, &starts, &mut output);
    }
    output
}

fn merge(into: &mut ExtractionOutput, from: ExtractionOutput) {
    into.candidates.extend(from.candidates);
    into.usages.extend(from.usages);
}

/// Plages internes des balises `<tag>...</tag>`, insensibles à la casse.
fn blocks(content: &str, tag: &str) -> Vec<Range<usize>> {
    let lower = content.to_ascii_lowercase();
    let open_tag = format!("<{tag}");
    let close_tag = format!("</{tag}>");
    let mut ranges = Vec::new();
    let mut cursor = 0;
    while let Some(offset) = lower[cursor..].find(&open_tag) {
        let open = cursor + offset;
        let Some(open_end) = lower[open..].find('>') else {
            break;
        };
        let start = open + open_end + 1;
        let Some(close_offset) = lower[start..].find(&close_tag) else {
            break;
        };
        let end = start + close_offset;
        ranges.push(start..end);
        cursor = end + close_tag.len();
    }
    ranges
}

/// Texte statique et attributs traduisibles du template.
fn collect_template_text(
    rel: &str,
    content: &str,
    range: Range<usize>,
    starts: &[usize],
    output: &mut ExtractionOutput,
) {
    let bytes = content.as_bytes();
    let mut index = range.start;
    let mut text_start: Option<usize> = None;
    let mut tag_start: Option<usize> = None;
    let mut tag_quote: Option<u8> = None;
    let mut in_mustache = false;

    while index < range.end {
        if let Some(start) = tag_start {
            match tag_quote {
                Some(quote) => {
                    if bytes[index] == quote {
                        tag_quote = None;
                    }
                }
                None => match bytes[index] {
                    b'\'' | b'"' => tag_quote = Some(bytes[index]),
                    b'>' => {
                        collect_attributes(rel, content, start, index, starts, output);
                        tag_start = None;
                    }
                    _ => {}
                },
            }
            index += 1;
            continue;
        }
        if in_mustache {
            if bytes[index..range.end].starts_with(b"}}") {
                in_mustache = false;
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        if bytes[index..range.end].starts_with(b"<!--") {
            flush_text(rel, content, text_start.take(), index, starts, output);
            index = bytes[index..range.end]
                .windows(3)
                .position(|window| window == b"-->")
                .map(|offset| index + offset + 3)
                .unwrap_or(range.end);
            continue;
        }
        if bytes[index] == b'<' {
            flush_text(rel, content, text_start.take(), index, starts, output);
            tag_start = Some(index);
            index += 1;
            continue;
        }
        if bytes[index..range.end].starts_with(b"{{") {
            flush_text(rel, content, text_start.take(), index, starts, output);
            in_mustache = true;
            index += 2;
            continue;
        }
        if text_start.is_none() {
            text_start = Some(index);
        }
        index += 1;
    }
    flush_text(rel, content, text_start, range.end, starts, output);
}

fn flush_text(
    rel: &str,
    content: &str,
    start: Option<usize>,
    end: usize,
    starts: &[usize],
    output: &mut ExtractionOutput,
) {
    let Some(start) = start else {
        return;
    };
    if end <= start {
        return;
    }
    let raw = &content[start..end];
    let trimmed = raw.trim();
    if trimmed.chars().count() < 2 || !trimmed.chars().any(char::is_alphabetic) {
        return;
    }
    let leading = raw.len() - raw.trim_start().len();
    let abs_start = start + leading;
    let abs_end = abs_start + trimmed.len();
    output.candidates.push(StringCandidate {
        file: rel.to_string(),
        text: trimmed.to_string(),
        kind: CandidateKind::HardcodedText,
        confidence: 35,
        span: span(content, starts, abs_start, abs_end),
    });
}

fn collect_attributes(
    rel: &str,
    content: &str,
    start: usize,
    end: usize,
    starts: &[usize],
    output: &mut ExtractionOutput,
) {
    let tag = &content[start..end];
    if tag.starts_with("</") || tag.starts_with("<!") || tag.starts_with("<?") {
        return;
    }
    let attribute = ATTRIBUTE.get_or_init(|| {
        Regex::new(r#"(?P<name>[A-Za-z_:][\w:.-]*)\s*=\s*"(?P<value>[^"]*)""#)
            .expect("regex attribut valide")
    });
    for captures in attribute.captures_iter(tag) {
        let name = captures
            .name("name")
            .expect("groupe name")
            .as_str()
            .to_ascii_lowercase();
        if name.starts_with(':')
            || name.starts_with('@')
            || name.starts_with('#')
            || name.starts_with("v-")
        {
            continue;
        }
        if !TRANSLATABLE_ATTRIBUTES.contains(&name.as_str()) {
            continue;
        }
        let value = captures.name("value").expect("groupe value");
        let text = value.as_str().trim();
        if text.is_empty() || !text.chars().any(char::is_alphabetic) {
            continue;
        }
        let abs_start = start + value.start();
        let abs_end = start + value.end();
        output.candidates.push(StringCandidate {
            file: rel.to_string(),
            text: text.to_string(),
            kind: CandidateKind::HardcodedText,
            confidence: 45,
            span: span(content, starts, abs_start, abs_end),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(output: &ExtractionOutput) -> Vec<&str> {
        output
            .usages
            .iter()
            .map(|usage| usage.key.as_str())
            .collect()
    }

    fn hardcoded(output: &ExtractionOutput) -> Vec<&str> {
        output
            .candidates
            .iter()
            .filter(|candidate| candidate.kind == CandidateKind::HardcodedText)
            .map(|candidate| candidate.text.as_str())
            .collect()
    }

    #[test]
    fn extracts_script_setup_calls() {
        let source = r#"<script setup lang="ts">
import { t } from 'i18n';
const title = t('home.title');
</script>
"#;
        let output = extract("src/Home.vue", source);
        assert_eq!(keys(&output), vec!["home.title"]);
    }

    #[test]
    fn extracts_template_calls_and_keeps_positions() {
        let source = "<template>\n  <h1>{{ $t('nav.home') }}</h1>\n</template>\n";
        let output = extract("src/Nav.vue", source);
        assert_eq!(keys(&output), vec!["nav.home"]);
        assert_eq!(output.usages[0].span.line, 2);
    }

    #[test]
    fn extracts_script_and_template_together() {
        let source = r#"<script>
export default { methods: { go() { return this.$t('actions.go'); } } };
</script>
<template>
  <p>{{ t("footer.legal") }}</p>
</template>
"#;
        let output = extract("src/Actions.vue", source);
        assert_eq!(keys(&output), vec!["actions.go", "footer.legal"]);
        assert_eq!(output.candidates.len(), 2);
    }

    #[test]
    fn ignores_dynamic_keys_and_comments() {
        let source = r#"<script>
// t('commented')
const label = t(`user.${id}`);
</script>
<template><p>{{ count }} éléments</p></template>
"#;
        let output = extract("src/Dynamic.vue", source);
        assert!(output.usages.is_empty());
        assert_eq!(hardcoded(&output), vec!["éléments"]);
    }

    #[test]
    fn keeps_i18n_calls_after_an_apostrophe_in_template_text() {
        let source = "<template>\n  <label>\n    <span />\n    Ajouter l'indicatif +237\n  </label>\n  <p>{{ $t('form.prefix') }}</p>\n</template>\n";
        let output = super::extract("app/form.vue", source);
        assert_eq!(output.usages.len(), 1);
        assert_eq!(output.usages[0].key, "form.prefix");
    }

    #[test]
    fn detects_template_text_and_translatable_attributes() {
        let source = r#"<template>
  <!-- ignore ceci -->
  <p>Bonjour le monde</p>
  <input placeholder="Rechercher" :title="dynamic" />
  <span aria-label="Fermer">x</span>
</template>
"#;
        let output = extract("src/Search.vue", source);
        assert_eq!(
            hardcoded(&output),
            vec!["Bonjour le monde", "Rechercher", "Fermer"]
        );
    }

    #[test]
    fn does_not_treat_greater_than_inside_attributes_as_tag_end() {
        let source = "<template>\n  <a :class=\"'[&>a]:underline'\">Aide</a>\n</template>\n";
        let output = extract("src/Link.vue", source);
        assert_eq!(hardcoded(&output), vec!["Aide"]);
    }

    #[test]
    fn skips_bound_attributes_and_mustache_text() {
        let source = r#"<template>
  <input :placeholder="label" v-bind:title="title" />
  <p>{{ message }}</p>
</template>
"#;
        let output = extract("src/Bound.vue", source);
        assert!(hardcoded(&output).is_empty());
    }
}
