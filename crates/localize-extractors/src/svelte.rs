use crate::markup;
use crate::ExtractionOutput;

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let scripts = markup::blocks(content, "script");
    let mut output = markup::extract_scripts(rel, content, &scripts);
    let body = markup::outside(content, &scripts);
    markup::merge(&mut output, markup::extract_markup(rel, content, &body));
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(source: &str) -> Vec<String> {
        extract("src/App.svelte", source)
            .usages
            .into_iter()
            .map(|usage| usage.key)
            .collect()
    }

    #[test]
    fn extracts_script_and_markup_calls() {
        let source = r#"<script lang="ts">
import { t } from 'i18n';
const title = t('home.title');
</script>

<h1>{$t('home.title')}</h1>
<button>{$t('actions.save')}</button>
"#;
        let keys = keys(source);
        assert!(keys.contains(&"home.title".to_string()));
        assert!(keys.contains(&"actions.save".to_string()));
    }
}
