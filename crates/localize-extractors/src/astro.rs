use crate::markup;
use crate::ExtractionOutput;

pub(crate) fn extract(rel: &str, content: &str) -> ExtractionOutput {
    let frontmatter = markup::frontmatter(content);
    let scripts = markup::blocks(content, "script");
    let mut excluded = scripts.clone();
    if let Some(range) = &frontmatter {
        excluded.push(range.clone());
    }
    excluded.sort_by_key(|range| range.start);

    let mut output = ExtractionOutput::default();
    if let Some(range) = frontmatter {
        markup::merge(&mut output, markup::extract_scripts(rel, content, &[range]));
    }
    markup::merge(&mut output, markup::extract_scripts(rel, content, &scripts));
    let body = markup::outside(content, &excluded);
    markup::merge(&mut output, markup::extract_markup(rel, content, &body));
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(source: &str) -> Vec<String> {
        extract("src/pages/index.astro", source)
            .usages
            .into_iter()
            .map(|usage| usage.key)
            .collect()
    }

    #[test]
    fn extracts_frontmatter_and_template_calls() {
        let source = r#"---
import { t } from '../i18n';
const title = t('home.title');
---
<html>
  <body>
    <h1>{$t('home.title')}</h1>
    <p>{$t('footer.legal')}</p>
  </body>
</html>
"#;
        let keys = keys(source);
        assert!(keys.contains(&"home.title".to_string()));
        assert!(keys.contains(&"footer.legal".to_string()));
    }
}
