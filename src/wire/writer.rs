//! Writes complete FinTS segments from typed payloads.

use crate::segments::{SegmentPayload, accepts_header};

/// Errors constructing a wire message. Never includes the input (it may be a PIN).
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum WriteError {
    /// A character is outside the data element's FinTS repertoire.
    #[error("character not permitted in FinTS text")]
    InvalidCharacter,
    /// A named schema field cannot represent its value.
    #[error("invalid FinTS field: {0}")]
    InvalidField(&'static str),
    /// The typed payload cannot be represented in its layout.
    #[error("invalid segment payload: {0}")]
    Payload(#[source] crate::serde::Error),
    /// The segment header is not representable.
    #[error("invalid FinTS segment header")]
    InvalidHeader,
    /// The message length exceeds the supported size.
    #[error("message too large")]
    MessageTooLarge,
}

/// Validated FinTS text (Formals B.4 and I.3).
///
/// Writing this value encodes ISO 8859-1, not UTF-8. Repertoire checks do not
/// enforce segment-specific constraints such as maximum length or allowed codes.
#[derive(Clone, Copy)]
pub struct WireText<'a>(&'a str);

impl<'a> WireText<'a> {
    /// Prepares an alphanumeric (`an`) element.
    pub fn an(text: &'a str) -> Result<Self, WriteError> {
        Self::validate(text.trim_matches(' '), false)
    }

    /// Checks the unescaped Latin-1 byte length of a required `an` field.
    pub(crate) fn an_required(
        text: &'a str,
        max_len: usize,
        field: &'static str,
    ) -> Result<Self, WriteError> {
        let value = Self::an(text)?;
        if !(1..=max_len).contains(&value.0.chars().count()) {
            return Err(WriteError::InvalidField(field));
        }
        Ok(value)
    }

    /// Prepares a space-trimmed `txt` element, allowing CR and LF.
    pub fn txt(text: &'a str) -> Result<Self, WriteError> {
        Self::txt_untrimmed(text.trim_matches(' '))
    }

    /// Preserves outer spaces for fields that require them, such as the
    /// `Freitextmeldung` in `HIKIM`. Applies the usual `txt` repertoire checks.
    pub fn txt_untrimmed(text: &'a str) -> Result<Self, WriteError> {
        Self::validate(text, true)
    }

    /// Checks the repertoire without allocating another copy of sensitive text.
    fn validate(text: &'a str, multiline: bool) -> Result<Self, WriteError> {
        if text.chars().all(|c| {
            matches!(c, ' '..='~' | '\u{a1}'..='\u{ff}') || (multiline && matches!(c, '\r' | '\n'))
        }) {
            Ok(Self(text))
        } else {
            Err(WriteError::InvalidCharacter)
        }
    }

    /// Appends validated text as escaped Latin-1 bytes.
    pub(crate) fn write_escaped(self, out: &mut Vec<u8>) {
        for c in self.0.chars() {
            write_escaped_byte(c as u8, out);
        }
    }
}

/// Writes non-binary data, prefixing each FinTS syntax character with `?`.
pub(super) fn write_escaped(data: &[u8], out: &mut Vec<u8>) {
    for &b in data {
        write_escaped_byte(b, out);
    }
}

/// Writes one wire-encoded byte, guarding syntax characters.
fn write_escaped_byte(b: u8, out: &mut Vec<u8>) {
    if matches!(b, b'+' | b':' | b'\'' | b'?' | b'@') {
        out.push(b'?');
    }
    out.push(b);
}

/// Writes bytes with `@NNN@` binary prefix (no escaping).
pub(crate) fn write_binary(data: &[u8], out: &mut Vec<u8>) {
    out.push(b'@');
    let mut buf = itoa::Buffer::new();
    out.extend_from_slice(buf.format(data.len()).as_bytes());
    out.push(b'@');
    out.extend_from_slice(data);
}

/// Appends complete typed segments to a message buffer.
pub struct MessageWriter<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> MessageWriter<'a> {
    /// Creates a new message writer.
    pub fn new(out: &'a mut Vec<u8>) -> Self {
        Self { out }
    }

    /// Appends a typed Serde payload under its layout's validated header.
    ///
    /// A reference, when required, is supplied by the caller. An encoding
    /// error leaves previously written segments untouched.
    pub fn write_payload<T: SegmentPayload>(
        &mut self,
        number: u16,
        reference: Option<u16>,
        payload: &T,
    ) -> Result<(), WriteError> {
        if !accepts_header::<T>(number, reference) || !payload.matches_header(number, reference) {
            return Err(WriteError::InvalidHeader);
        }
        super::validate_segment_header(T::TYPE, number, T::VERSION, reference)
            .map_err(|_| WriteError::InvalidHeader)?;
        let id = WireText::an(T::TYPE)?;
        let body = crate::serde::ser::to_body(payload).map_err(WriteError::Payload)?;

        id.write_escaped(self.out);
        let mut buf = itoa::Buffer::new();
        for field in [Some(number), Some(T::VERSION), reference]
            .into_iter()
            .flatten()
        {
            self.out.push(b':');
            self.out.extend_from_slice(buf.format(field).as_bytes());
        }
        self.out.extend_from_slice(&body);
        self.out.push(b'\'');
        Ok(())
    }

    /// Returns the underlying buffer.
    pub fn into_inner(self) -> &'a mut Vec<u8> {
        self.out
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::{MessageWriter, SegmentPayload, WireText, WriteError};

    /// Checks every Latin-1 character against the common I.3 repertoire.
    #[test]
    fn latin1_text_repertoire_and_escaping() {
        for b in 0..=u8::MAX {
            let text = format!("a{}z", char::from(b));
            let valid = matches!(b, 0x20..=0x7e | 0xa1..=0xff);
            let multiline = matches!(b, b'\r' | b'\n');
            assert_eq!(WireText::an(&text).is_ok(), valid);
            let encoded = WireText::txt(&text);
            assert_eq!(encoded.is_ok(), valid || multiline);
            if let Ok(value) = encoded {
                let mut out = Vec::new();
                value.write_escaped(&mut out);
                if b"+:'?@".contains(&b) {
                    assert_eq!(out, [b'a', b'?', b, b'z']);
                } else {
                    assert_eq!(out, [b'a', b, b'z']);
                }
            }
        }
        for invalid in ["\u{100}", "x\u{20ac}", "\u{1f600}"] {
            assert!(matches!(
                WireText::txt(invalid),
                Err(WriteError::InvalidCharacter)
            ));
        }
    }

    /// A referenced payload with a Latin-1 identifier containing a delimiter.
    #[derive(Deserialize, Serialize)]
    struct Reply;

    impl SegmentPayload for Reply {
        const TYPE: &'static str = "HI\u{dc}:AB";
        const VERSION: u16 = 1;
    }

    #[test]
    fn writes_escaped_header_and_rejects_invalid_numbers_atomically() {
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        writer
            .write_payload(2, Some(999), &Reply)
            .expect("valid header");
        for (number, reference) in [(0, 1), (1000, 1), (2, 0), (2, 1000)] {
            assert_eq!(
                writer.write_payload(number, Some(reference), &Reply),
                Err(WriteError::InvalidHeader)
            );
        }
        assert_eq!(bytes, b"HI\xdc?:AB:2:1:999'");
    }
}
