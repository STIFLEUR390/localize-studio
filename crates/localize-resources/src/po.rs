use std::path::Path;

use crate::ResourceError;

/// Lit un fichier PO/POT gettext simple (msgid/msgstr, multi-lignes, échappements).
pub fn parse_po_entries(
    path: &Path,
    content: &str,
) -> Result<Vec<(String, String)>, ResourceError> {
    let mut entries = Vec::new();
    let mut msgid: Option<String> = None;
    let mut msgstr: Option<String> = None;
    let mut field = Field::None;

    let flush = |msgid: &mut Option<String>,
                 msgstr: &mut Option<String>,
                 entries: &mut Vec<(String, String)>| {
        if let Some(id) = msgid.take() {
            if !id.is_empty() {
                entries.push((id, msgstr.take().unwrap_or_default()));
            }
        }
        *msgstr = None;
    };

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            flush(&mut msgid, &mut msgstr, &mut entries);
            field = Field::None;
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("msgid ") {
            flush(&mut msgid, &mut msgstr, &mut entries);
            msgid = Some(unquote(rest).map_err(|message| ResourceError::Po {
                path: path.to_path_buf(),
                message,
            })?);
            field = Field::Msgid;
            continue;
        }
        if let Some(rest) = line.strip_prefix("msgstr[0] ") {
            msgstr = Some(unquote(rest).map_err(|message| ResourceError::Po {
                path: path.to_path_buf(),
                message,
            })?);
            field = Field::Msgstr;
            continue;
        }
        if let Some(rest) = line.strip_prefix("msgstr ") {
            msgstr = Some(unquote(rest).map_err(|message| ResourceError::Po {
                path: path.to_path_buf(),
                message,
            })?);
            field = Field::Msgstr;
            continue;
        }
        if line.starts_with('"') {
            let fragment = unquote(line).map_err(|message| ResourceError::Po {
                path: path.to_path_buf(),
                message,
            })?;
            match field {
                Field::Msgid => {
                    if let Some(value) = msgid.as_mut() {
                        value.push_str(&fragment);
                    }
                }
                Field::Msgstr => {
                    if let Some(value) = msgstr.as_mut() {
                        value.push_str(&fragment);
                    } else {
                        msgstr = Some(fragment);
                    }
                }
                Field::None => {}
            }
        }
        // msgctxt, msgid_plural, msgstr[n>0] et entrées obsolètes sont ignorés.
    }
    flush(&mut msgid, &mut msgstr, &mut entries);
    Ok(entries)
}

#[derive(Clone, Copy)]
enum Field {
    None,
    Msgid,
    Msgstr,
}

fn unquote(value: &str) -> Result<String, String> {
    let value = value.trim();
    let inner = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or_else(|| format!("chaîne PO invalide : {value}"))?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(character) = chars.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some(other) => out.push(other),
            None => return Err("échappement PO incomplet".into()),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiline_and_escaped_entries() {
        let source = r#"
#: src/app.php:3
msgid "Hello"
msgstr "Bonjour"

msgid ""
"multi "
"line"
msgstr ""
"plusieurs "
"lignes"

msgid "quote"
msgstr "l'apostrophe \"ok\""
"#;
        assert_eq!(
            parse_po_entries(Path::new("fr.po"), source).unwrap(),
            vec![
                ("Hello".to_string(), "Bonjour".to_string()),
                ("multi line".to_string(), "plusieurs lignes".to_string()),
                ("quote".to_string(), "l'apostrophe \"ok\"".to_string()),
            ]
        );
    }

    #[test]
    fn keeps_untranslated_entries() {
        assert_eq!(
            parse_po_entries(Path::new("fr.po"), "msgid \"Hello\"\nmsgstr \"\"\n").unwrap(),
            vec![("Hello".to_string(), String::new())]
        );
    }
}
