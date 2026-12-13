use std::ops::Range;

use crate::{js, ExtractionOutput};

/// Plages internes des balises `<tag>...</tag>`, insensibles à la casse.
pub(crate) fn blocks(content: &str, tag: &str) -> Vec<Range<usize>> {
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

/// Complément des plages exclues.
pub(crate) fn outside(content: &str, excluded: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut cursor = 0;
    for range in excluded {
        if range.start > cursor {
            ranges.push(cursor..range.start);
        }
        cursor = cursor.max(range.end);
    }
    if cursor < content.len() {
        ranges.push(cursor..content.len());
    }
    ranges
}

pub(crate) fn extract_scripts(
    rel: &str,
    content: &str,
    ranges: &[Range<usize>],
) -> ExtractionOutput {
    let mut output = ExtractionOutput::default();
    for range in ranges {
        merge(&mut output, js::extract(rel, content, range.clone()));
    }
    output
}

pub(crate) fn extract_markup(
    rel: &str,
    content: &str,
    ranges: &[Range<usize>],
) -> ExtractionOutput {
    let mut output = ExtractionOutput::default();
    for range in ranges {
        merge(
            &mut output,
            js::extract_i18n_only(rel, content, range.clone()),
        );
    }
    output
}

pub(crate) fn merge(into: &mut ExtractionOutput, from: ExtractionOutput) {
    into.candidates.extend(from.candidates);
    into.usages.extend(from.usages);
}

/// Frontmatter Astro : `--- ... ---` en tête de fichier.
pub(crate) fn frontmatter(content: &str) -> Option<Range<usize>> {
    let offset = content.len() - content.trim_start().len();
    let rest = &content[offset..];
    let start = rest.strip_prefix("---")?;
    let _ = start;
    let body_start = offset + 3;
    let body = &content[body_start..];
    let close = body.find("\n---")?;
    Some(body_start..body_start + close)
}
