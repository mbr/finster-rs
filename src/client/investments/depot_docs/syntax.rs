//! Frames a single SWIFT page and checks sequence nesting before projection.

use super::ParseError;

/// One field and any continuation lines, with normalized LF separators.
pub(super) struct Field {
    /// SWIFT tag without delimiters.
    pub tag: String,
    /// Complete field body, including qualifier punctuation.
    pub value: String,
}

/// A balanced named sequence. Child fields never enter the parent's list.
pub(super) struct Sequence {
    /// Matched `16R`/`16S` name.
    pub name: String,
    /// Direct fields in arrival order.
    pub fields: Vec<Field>,
    /// Direct child sequences in arrival order.
    pub children: Vec<Self>,
}

impl Sequence {
    /// Requires exactly one direct field with this tag.
    pub fn one(&self, tag: &'static str) -> Result<&str, ParseError> {
        let mut matches = self.fields.iter().filter(|f| f.tag == tag);
        let value = matches.next().ok_or(ParseError::Invalid(tag))?;
        if matches.next().is_some() {
            return Err(ParseError::Invalid(tag));
        }
        Ok(&value.value)
    }
}

/// Splits tagged lines without recognizing delimiter-like text inside a field.
pub(super) fn sequences(input: &[u8]) -> Result<Vec<Sequence>, ParseError> {
    let mut stack: Vec<Sequence> = Vec::new();
    let mut roots = Vec::new();
    let mut continuable = false;
    let mut lines = input.split(|&b| b == b'\n').peekable();
    if matches!(lines.peek(), Some(&b"" | &b"\r")) {
        lines.next();
    }
    while let Some(bytes) = lines.next() {
        let bytes = if lines.peek().is_some() {
            bytes.strip_suffix(b"\r").unwrap_or(bytes)
        } else {
            bytes
        };
        if bytes == b"-" {
            if !stack.is_empty() {
                return Err(ParseError::Invalid("unclosed sequence at page end"));
            }
            if lines.next().is_some_and(|s| !s.is_empty()) || lines.next().is_some() {
                return Err(ParseError::Invalid("trailing page data"));
            }
            return Ok(roots);
        }
        if bytes
            .iter()
            .any(|b| b.is_ascii_control() || (0x80..0xa0).contains(b))
        {
            return Err(ParseError::Invalid("control byte"));
        }
        let text: String = bytes.iter().copied().map(char::from).collect();
        if let Some(rest) = text.strip_prefix(':') {
            let (tag, value) = rest
                .split_once(':')
                .ok_or(ParseError::Invalid("field tag"))?;
            if !(2..=3).contains(&tag.len())
                || !tag.as_bytes()[..2].iter().all(u8::is_ascii_digit)
                || tag
                    .as_bytes()
                    .get(2)
                    .is_some_and(|b| !b.is_ascii_uppercase())
            {
                return Err(ParseError::Invalid("field tag"));
            }
            continuable = false;
            match tag {
                "16R" => {
                    if stack.len() >= 4
                        || value.is_empty()
                        || !value.bytes().all(|b| b.is_ascii_uppercase())
                    {
                        return Err(ParseError::Invalid("sequence name or depth"));
                    }
                    stack.push(Sequence {
                        name: value.to_owned(),
                        fields: Vec::new(),
                        children: Vec::new(),
                    });
                }
                "16S" => {
                    let seq = stack
                        .pop()
                        .filter(|s| s.name == value)
                        .ok_or(ParseError::Invalid("unmatched sequence end"))?;
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(seq);
                    } else {
                        roots.push(seq);
                    }
                }
                _ => {
                    let scope = stack
                        .last_mut()
                        .ok_or(ParseError::Invalid("unscoped field"))?;
                    scope.fields.push(Field {
                        tag: tag.to_owned(),
                        value: value.to_owned(),
                    });
                    continuable = true;
                }
            }
        } else if continuable && !text.starts_with('-') {
            let field = stack
                .last_mut()
                .and_then(|s| s.fields.last_mut())
                .ok_or(ParseError::Invalid("orphan continuation"))?;
            field.value.push('\n');
            field.value.push_str(&text);
        } else {
            return Err(ParseError::Invalid("unexpected line"));
        }
    }
    Err(ParseError::Invalid("missing page terminator"))
}
