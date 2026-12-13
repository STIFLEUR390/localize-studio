use std::ops::Range;

/// Littéral chaîne ou gabarit trouvé dans le code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Literal {
    pub value: String,
    pub start: usize,
    pub end: usize,
    pub dynamic: bool,
}

/// Scanne une plage de code en ignorant commentaires et échappements.
pub(crate) fn literals(content: &str, range: Range<usize>) -> Vec<Literal> {
    let bytes = content.as_bytes();
    let mut found = Vec::new();
    let mut index = range.start;
    while index < range.end {
        match bytes[index] {
            b'/' if index + 1 < range.end && bytes[index + 1] == b'/' => {
                index = skip_line(content, index + 2, range.end);
            }
            b'/' if index + 1 < range.end && bytes[index + 1] == b'*' => {
                index = skip_block(content, index + 2, range.end);
            }
            b'/' if regex_start(content, index) => {
                index = skip_regex(content, index + 1, range.end);
            }
            quote @ (b'\'' | b'"') => match quoted(content, index, range.end, quote) {
                Some((literal, next)) => {
                    found.push(literal);
                    index = next;
                }
                // Guillemet non fermé sur la ligne : texte du template, pas un littéral.
                None => index += 1,
            },
            b'`' => {
                let (literal, next) = template(content, index, range.end);
                found.push(literal);
                index = next;
            }
            _ => index += 1,
        }
    }
    found
}

fn quoted(content: &str, start: usize, end: usize, quote: u8) -> Option<(Literal, usize)> {
    let bytes = content.as_bytes();
    let mut index = start + 1;
    while index < end {
        match bytes[index] {
            b'\\' => index += 2,
            byte if byte == quote => {
                return Some((
                    Literal {
                        value: content[start + 1..index].to_string(),
                        start,
                        end: index + 1,
                        dynamic: false,
                    },
                    index + 1,
                ));
            }
            // Une chaîne JS ne traverse pas une ligne : sans cela une apostrophe
            // du texte du template (l'indicatif) avale le reste du fichier.
            b'\n' => return None,
            _ => index += 1,
        }
    }
    None
}

fn template(content: &str, start: usize, end: usize) -> (Literal, usize) {
    let bytes = content.as_bytes();
    let mut index = start + 1;
    let mut dynamic = false;
    while index < end {
        match bytes[index] {
            b'\\' => index += 2,
            b'$' if index + 1 < end && bytes[index + 1] == b'{' => {
                dynamic = true;
                index += 2;
            }
            b'`' => {
                return (
                    Literal {
                        value: content[start + 1..index].to_string(),
                        start,
                        end: index + 1,
                        dynamic,
                    },
                    index + 1,
                );
            }
            _ => index += 1,
        }
    }
    (
        Literal {
            value: content[start + 1..end.min(content.len())].to_string(),
            start,
            end: end.min(content.len()),
            dynamic,
        },
        end,
    )
}

/// Un `/` ouvre une regex s'il suit un opérateur ou un début d'expression.
fn regex_start(content: &str, index: usize) -> bool {
    let bytes = content.as_bytes();
    let mut cursor = index;
    while cursor > 0 {
        cursor -= 1;
        if !bytes[cursor].is_ascii_whitespace() {
            return b"=([{,:;!&|?+-*%^~".contains(&bytes[cursor]);
        }
    }
    true
}

fn skip_regex(content: &str, start: usize, end: usize) -> usize {
    let bytes = content.as_bytes();
    let mut index = start;
    let mut in_class = false;
    while index < end {
        match bytes[index] {
            b'\\' => index += 2,
            b'[' => {
                in_class = true;
                index += 1;
            }
            b']' => {
                in_class = false;
                index += 1;
            }
            b'/' if !in_class => {
                index += 1;
                while index < end && bytes[index].is_ascii_alphabetic() {
                    index += 1;
                }
                return index;
            }
            _ => index += 1,
        }
    }
    end
}

fn skip_line(content: &str, start: usize, end: usize) -> usize {
    content.as_bytes()[start..end]
        .iter()
        .position(|byte| *byte == b'\n')
        .map(|offset| start + offset + 1)
        .unwrap_or(end)
}

fn skip_block(content: &str, start: usize, end: usize) -> usize {
    content.as_bytes()[start..end]
        .windows(2)
        .position(|pair| pair == b"*/")
        .map(|offset| start + offset + 2)
        .unwrap_or(end)
}

pub(crate) fn line_starts(content: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, byte) in content.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    starts
}

pub(crate) fn span(
    content: &str,
    starts: &[usize],
    start: usize,
    end: usize,
) -> localize_domain::SourceSpan {
    let line = starts
        .partition_point(|line_start| *line_start <= start)
        .saturating_sub(1);
    let line_start = starts[line];
    let column = content[line_start..start].chars().count() as u32 + 1;
    localize_domain::SourceSpan {
        line: line as u32 + 1,
        column,
        start: start as u32,
        end: end as u32,
    }
}

/// Fenêtre de code précédant un littéral, pour reconnaître l'appel i18n.
pub(crate) fn prefix_window(content: &str, start: usize, limit: usize) -> String {
    let mut chars: Vec<char> = content[..start].chars().rev().take(limit).collect();
    chars.reverse();
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(content: &str) -> Vec<(String, bool)> {
        literals(content, 0..content.len())
            .into_iter()
            .map(|literal| (literal.value, literal.dynamic))
            .collect()
    }

    #[test]
    fn skips_regex_literals() {
        let source = "const re = /['\"]/; const x = t('home.title');";
        assert_eq!(values(source), vec![("home.title".to_string(), false)]);
    }

    #[test]
    fn skips_comments_and_reads_quotes() {
        let source = "// 'a'\n/* \"b\" */ const x = 'c'; const y = \"d\";";
        assert_eq!(
            values(source),
            vec![("c".to_string(), false), ("d".to_string(), false)]
        );
    }

    #[test]
    fn flags_dynamic_templates_and_honors_escapes() {
        let source = "const a = `plain`; const b = `user.${id}`; const c = 'it\\'s';";
        assert_eq!(
            values(source),
            vec![
                ("plain".to_string(), false),
                ("user.${id}".to_string(), true),
                ("it\\'s".to_string(), false),
            ]
        );
    }

    #[test]
    fn computes_line_and_column() {
        let source = "line1\n  t('key')\n";
        let starts = line_starts(source);
        let literal = &literals(source, 0..source.len())[0];
        let span = span(source, &starts, literal.start, literal.end);
        assert_eq!(span.line, 2);
        assert_eq!(span.column, 5);
    }
}
