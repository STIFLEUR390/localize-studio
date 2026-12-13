use std::path::Path;

use crate::ResourceError;

/// Lit un fichier de ressources PHP/Laravel (`return ['key' => 'value'];`).
pub fn parse_php_entries(
    path: &Path,
    content: &str,
) -> Result<Vec<(String, String)>, ResourceError> {
    let mut parser = PhpParser {
        bytes: content.as_bytes(),
        index: 0,
    };
    parser.skip_to_return().ok_or_else(|| ResourceError::Php {
        path: path.to_path_buf(),
        message: "aucun tableau `return [...]` trouvé".into(),
    })?;
    let value = parser.parse_value().map_err(|message| ResourceError::Php {
        path: path.to_path_buf(),
        message,
    })?;
    let mut entries = Vec::new();
    flatten(&value, &mut Vec::new(), &mut entries);
    Ok(entries)
}

enum PhpValue {
    String(String),
    Number(String),
    Array(Vec<(Option<String>, PhpValue)>),
    Other,
}

fn flatten(value: &PhpValue, prefix: &mut Vec<String>, out: &mut Vec<(String, String)>) {
    match value {
        PhpValue::String(text) => {
            if !prefix.is_empty() {
                out.push((prefix.join("."), text.clone()));
            }
        }
        PhpValue::Array(entries) => {
            for (key, value) in entries {
                if let Some(key) = key {
                    prefix.push(key.clone());
                    flatten(value, prefix, out);
                    prefix.pop();
                } else {
                    flatten(value, prefix, out);
                }
            }
        }
        PhpValue::Number(_) | PhpValue::Other => {}
    }
}

struct PhpParser<'a> {
    bytes: &'a [u8],
    index: usize,
}

impl PhpParser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn skip_space(&mut self) {
        loop {
            while self.peek().is_some_and(|byte| byte.is_ascii_whitespace()) {
                self.index += 1;
            }
            if self.bytes[self.index..].starts_with(b"//")
                || self.bytes[self.index..].starts_with(b"#")
            {
                while self.peek().is_some_and(|byte| byte != b'\n') {
                    self.index += 1;
                }
                continue;
            }
            if self.bytes[self.index..].starts_with(b"/*") {
                self.index += 2;
                while self.index + 1 < self.bytes.len()
                    && &self.bytes[self.index..self.index + 2] != b"*/"
                {
                    self.index += 1;
                }
                self.index = (self.index + 2).min(self.bytes.len());
                continue;
            }
            break;
        }
    }

    fn skip_to_return(&mut self) -> Option<()> {
        self.skip_space();
        let needle = b"return";
        let offset = self
            .bytes
            .windows(needle.len())
            .position(|window| window == needle)?;
        self.index = offset + needle.len();
        self.skip_space();
        Some(())
    }

    fn parse_value(&mut self) -> Result<PhpValue, String> {
        self.skip_space();
        let Some(byte) = self.peek() else {
            return Err("valeur PHP manquante".into());
        };
        match byte {
            b'[' => self.parse_array(b']'),
            b'a' if self.bytes[self.index..].starts_with(b"array(") => {
                self.index += b"array(".len();
                self.parse_array_body(b')')
            }
            b'\'' | b'"' => self.parse_string(byte).map(PhpValue::String),
            byte if byte.is_ascii_digit() || byte == b'-' => {
                let start = self.index;
                self.index += 1;
                while self
                    .peek()
                    .is_some_and(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-'))
                {
                    self.index += 1;
                }
                Ok(PhpValue::Number(
                    String::from_utf8_lossy(&self.bytes[start..self.index]).into_owned(),
                ))
            }
            byte if byte.is_ascii_alphabetic() => {
                let start = self.index;
                while self
                    .peek()
                    .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                {
                    self.index += 1;
                }
                let keyword = &self.bytes[start..self.index];
                if matches!(keyword, b"true" | b"false" | b"null") {
                    Ok(PhpValue::Other)
                } else {
                    Err(format!(
                        "valeur PHP non supportée : {}",
                        String::from_utf8_lossy(keyword)
                    ))
                }
            }
            other => Err(format!("caractère PHP inattendu : {}", other as char)),
        }
    }

    fn parse_array(&mut self, close: u8) -> Result<PhpValue, String> {
        self.index += 1;
        self.parse_array_body(close)
    }

    fn parse_array_body(&mut self, close: u8) -> Result<PhpValue, String> {
        let mut entries = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                Some(byte) if byte == close => {
                    self.index += 1;
                    break;
                }
                Some(b',') => {
                    self.index += 1;
                    continue;
                }
                None => return Err("tableau PHP non terminé".into()),
                _ => {}
            }
            let first = self.parse_value()?;
            self.skip_space();
            if self.bytes[self.index..].starts_with(b"=>") {
                self.index += 2;
                let key = match first {
                    PhpValue::String(key) | PhpValue::Number(key) => key,
                    PhpValue::Other => return Err("clé de tableau PHP invalide".into()),
                    PhpValue::Array(_) => return Err("clé de tableau PHP invalide".into()),
                };
                let value = self.parse_value()?;
                entries.push((Some(key), value));
            } else {
                entries.push((None, first));
            }
            self.skip_space();
            if self.peek() == Some(b',') {
                self.index += 1;
            }
        }
        Ok(PhpValue::Array(entries))
    }

    fn parse_string(&mut self, quote: u8) -> Result<String, String> {
        self.index += 1;
        let mut out = Vec::new();
        while let Some(byte) = self.peek() {
            match byte {
                b'\\' => {
                    self.index += 1;
                    if let Some(escaped) = self.peek() {
                        let mapped = match escaped {
                            b'n' => b'\n',
                            b't' => b'\t',
                            other => other,
                        };
                        out.push(mapped);
                        self.index += 1;
                    }
                }
                byte if byte == quote => {
                    self.index += 1;
                    return Ok(String::from_utf8_lossy(&out).into_owned());
                }
                other => {
                    out.push(other);
                    self.index += 1;
                }
            }
        }
        Err("chaîne PHP non terminée".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entries(source: &str) -> Vec<(String, String)> {
        parse_php_entries(PathBuf::from("messages.php").as_path(), source).unwrap()
    }

    #[test]
    fn parses_nested_laravel_arrays() {
        let source = r#"<?php
return [
    'welcome' => 'Welcome',
    'nested' => ['title' => 'Title', 'count' => 3],
    // commentaire
    'save' => "Save",
];"#;
        assert_eq!(
            entries(source),
            vec![
                ("welcome".to_string(), "Welcome".to_string()),
                ("nested.title".to_string(), "Title".to_string()),
                ("save".to_string(), "Save".to_string())
            ]
        );
    }

    #[test]
    fn parses_array_syntax_and_escapes() {
        let source = r#"<?php
return array(
    'quote' => 'it\'s',
    'double' => "line\nbreak",
);"#;
        assert_eq!(
            entries(source),
            vec![
                ("quote".to_string(), "it's".to_string()),
                ("double".to_string(), "line\nbreak".to_string())
            ]
        );
    }

    #[test]
    fn rejects_files_without_an_array() {
        let error = parse_php_entries(Path::new("x.php"), "<?php echo 'no';");
        assert!(matches!(error, Err(ResourceError::Php { .. })));
    }
}
