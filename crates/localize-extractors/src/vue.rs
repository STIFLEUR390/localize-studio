use std::ops::Range;

use crate::js;
use crate::ExtractionOutput;

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let mut output = ExtractionOutput::default();
    for range in blocks(content, "script") {
        merge(&mut output, js::extract(rel, content, range));
    }
    for range in blocks(content, "template") {
        merge(&mut output, js::extract(rel, content, range));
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
<template><p>static text</p></template>
"#;
        let output = extract("src/Dynamic.vue", source);
        assert!(output.usages.is_empty());
    }
}
