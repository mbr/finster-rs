//! Type-safe writers for constructing FinTS wire format messages.
//!
//! Pass [`WireText::an`] or [`WireText::txt`] values to [`DegWriter::de`] for
//! Unicode input. Byte slices passed to `de` are already wire encoded: they
//! are escaped but not transcoded or trimmed. Use [`DegWriter::de_binary`] for
//! binary data, including nested messages.

/// Errors constructing a wire message. Never includes the input (it may be a PIN).
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum WriteError {
    /// A character is outside the data element's FinTS repertoire.
    #[error("character not permitted in FinTS text")]
    InvalidCharacter,
    /// A named schema field cannot represent its value.
    #[error("invalid FinTS field: {0}")]
    InvalidField(&'static str),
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
}

/// Trait for types that can be written as a data element.
pub trait WriteDe {
    /// Writes this value as a data element to the output buffer.
    ///
    /// The implementation should write escaped content (no `@NNN@` prefix).
    fn write_de(&self, out: &mut Vec<u8>);
}

/// Trait for types that can be written as a data element group.
pub trait WriteDeg {
    /// Writes this value as a DEG using the provided writer.
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError>;
}

impl WriteDe for u16 {
    fn write_de(&self, out: &mut Vec<u8>) {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*self).as_bytes());
    }
}

impl WriteDe for u32 {
    fn write_de(&self, out: &mut Vec<u8>) {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*self).as_bytes());
    }
}

impl WriteDe for WireText<'_> {
    fn write_de(&self, out: &mut Vec<u8>) {
        for c in self.0.chars() {
            write_escaped_byte(c as u8, out);
        }
    }
}

impl WriteDe for [u8] {
    fn write_de(&self, out: &mut Vec<u8>) {
        write_escaped(self, out);
    }
}

impl<T: WriteDe + ?Sized> WriteDe for &T {
    fn write_de(&self, out: &mut Vec<u8>) {
        (*self).write_de(out);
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

/// Writer for constructing FinTS messages.
///
/// Provides a type-safe API for writing segments. Obtain a [`SegmentWriter`] via
/// [`MessageWriter::segment()`], then write DEGs via [`SegmentWriter::deg()`].
pub struct MessageWriter<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> MessageWriter<'a> {
    /// Creates a new message writer.
    pub fn new(out: &'a mut Vec<u8>) -> Self {
        Self { out }
    }

    /// Starts a new segment with the given header.
    ///
    /// The segment is terminated automatically when the returned [`SegmentWriter`] is dropped.
    pub fn segment(
        &mut self,
        seg_type: &str,
        seg_num: u16,
        version: u16,
    ) -> Result<SegmentWriter<'_>, WriteError> {
        self.start_segment(seg_type, seg_num, version, None)
    }

    /// Starts a bank response segment referencing a customer segment (B.5.1).
    pub fn segment_with_reference(
        &mut self,
        seg_type: &str,
        seg_num: u16,
        version: u16,
        reference: u16,
    ) -> Result<SegmentWriter<'_>, WriteError> {
        self.start_segment(seg_type, seg_num, version, Some(reference))
    }

    /// Writes a validated header before opening the segment body.
    fn start_segment(
        &mut self,
        seg_type: &str,
        seg_num: u16,
        version: u16,
        reference: Option<u16>,
    ) -> Result<SegmentWriter<'_>, WriteError> {
        super::validate_segment_header(seg_type, seg_num, version, reference)
            .map_err(|_| WriteError::InvalidHeader)?;
        WireText::an(seg_type)?.write_de(self.out);
        self.out.push(b':');
        let mut buf = itoa::Buffer::new();
        self.out.extend_from_slice(buf.format(seg_num).as_bytes());
        self.out.push(b':');
        self.out.extend_from_slice(buf.format(version).as_bytes());
        if let Some(reference) = reference {
            self.out.push(b':');
            self.out.extend_from_slice(buf.format(reference).as_bytes());
        }
        Ok(SegmentWriter { out: self.out })
    }

    /// Appends a typed Serde payload under its layout's validated header.
    ///
    /// A reference, when required, is supplied by the caller. An encoding
    /// error leaves previously written segments untouched.
    pub fn write_payload<T: crate::segments::SegmentPayload + ::serde::Serialize>(
        &mut self,
        number: u16,
        reference: Option<u16>,
        payload: &T,
    ) -> Result<(), WriteError> {
        if !crate::segments::accepts_header::<T>(number, reference)
            || !payload.matches_header(number, reference)
        {
            return Err(WriteError::InvalidHeader);
        }
        self.append_with_reference(T::TYPE, number, T::VERSION, reference, |seg| {
            let body = crate::serde::ser::to_body(payload)
                .map_err(|_| WriteError::InvalidField("segment body"))?;
            seg.out.extend_from_slice(&body);
            Ok(())
        })
    }

    /// Appends a complete segment, restoring the buffer on encoding errors.
    pub(crate) fn append_segment(
        &mut self,
        kind: &str,
        number: u16,
        version: u16,
        write: impl FnOnce(&mut SegmentWriter) -> Result<(), WriteError>,
    ) -> Result<(), WriteError> {
        self.append_with_reference(kind, number, version, None, write)
    }

    /// Appends a complete segment with an optional reference, or restores the buffer.
    pub(crate) fn append_with_reference(
        &mut self,
        kind: &str,
        number: u16,
        version: u16,
        reference: Option<u16>,
        write: impl FnOnce(&mut SegmentWriter) -> Result<(), WriteError>,
    ) -> Result<(), WriteError> {
        let start = self.out.len();
        let result = write(&mut self.start_segment(kind, number, version, reference)?);
        if result.is_err() {
            self.out.truncate(start);
        }
        result
    }

    /// Returns the underlying buffer.
    pub fn into_inner(self) -> &'a mut Vec<u8> {
        self.out
    }
}

/// Writer for a single segment.
///
/// Obtained from [`MessageWriter::segment()`]. Automatically writes the segment terminator
/// (`'`) when dropped.
pub struct SegmentWriter<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> SegmentWriter<'a> {
    /// Starts a new data element group.
    ///
    /// Write data elements via the returned [`DegWriter`].
    pub fn deg(&mut self) -> DegWriter<'_> {
        self.out.push(b'+');
        DegWriter {
            out: self.out,
            de_count: 0,
        }
    }

    /// Appends validated text-only groups. Binary elements require `de_binary`.
    pub(crate) fn write_raw_body(&mut self, body: &[super::RawDeg]) -> Result<(), WriteError> {
        for group in body {
            self.out.push(b'+');
            group.write(self.out);
        }
        Ok(())
    }

    /// Writes a complete DEG using a [`WriteDeg`] implementor.
    pub fn write_deg<T: WriteDeg>(&mut self, value: &T) -> Result<(), WriteError> {
        value.write_deg(&mut self.deg())
    }
}

impl Drop for SegmentWriter<'_> {
    fn drop(&mut self) {
        self.out.push(b'\'');
    }
}

/// Writer for a data element group.
///
/// Obtained from [`SegmentWriter::deg()`]. Handles `:` separators between data elements
/// automatically.
pub struct DegWriter<'a> {
    out: &'a mut Vec<u8>,
    de_count: usize,
}

impl<'a> DegWriter<'a> {
    /// Writes a data element using the [`WriteDe`] trait.
    pub fn de<T: WriteDe>(&mut self, value: T) -> &mut Self {
        if self.de_count > 0 {
            self.out.push(b':');
        }
        value.write_de(self.out);
        self.de_count += 1;
        self
    }

    /// Writes a data element in binary format (`@NNN@...`).
    pub fn de_binary(&mut self, data: &[u8]) -> &mut Self {
        if self.de_count > 0 {
            self.out.push(b':');
        }
        write_binary(data, self.out);
        self.de_count += 1;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{MessageWriter, WireText, WriteDe, WriteError};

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
                value.write_de(&mut out);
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

    /// Only Unicode text is trimmed and transcoded; binary is length-delimited.
    #[test]
    fn referenced_header_and_mixed_wire_fields() {
        let mut bytes = Vec::new();
        let mut msg = MessageWriter::new(&mut bytes);
        msg.segment_with_reference("HIRMS", 2, 2, 999)
            .expect("valid reference")
            .deg()
            .de(WireText::an("  M\u{fc}nchen  ").expect("valid an"))
            .de(WireText::txt("\r\n").expect("valid txt"))
            .de(b" \xff+ ".as_slice())
            .de_binary(b" \0\xff?+' ");
        assert_eq!(
            bytes,
            b"HIRMS:2:2:999+M\xfcnchen:\r\n: \xff?+ :@7@ \0\xff?+' '"
        );
    }

    /// HIKIM has a trimmed subject but must retain outer spaces in its body.
    #[test]
    fn bank_free_text_preserves_spaces() {
        let mut bytes = Vec::new();
        let mut msg = MessageWriter::new(&mut bytes);
        let mut seg = msg.segment("HIKIM", 2, 2).expect("valid header");
        seg.deg()
            .de(WireText::an("  Info ").expect("valid subject"));
        seg.deg()
            .de(WireText::txt_untrimmed("  Gr\u{fc}\u{df}e+\r\n ").expect("valid free text"));
        drop(seg);
        assert_eq!(bytes, b"HIKIM:2:2+Info+  Gr\xfc\xdfe?+\r\n '");
        assert!(matches!(
            WireText::txt_untrimmed(" \u{20ac} "),
            Err(WriteError::InvalidCharacter)
        ));
    }

    /// Header identifiers use the same encoding and escaping as other `an` fields.
    #[test]
    fn writes_latin1_and_syntax_in_header_identifier() {
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .segment("HI\u{dc}:AB", 2, 1)
            .expect("six wire characters");
        assert_eq!(bytes, b"HI\xdc?:AB:2:1'");
    }

    /// Invalid headers must leave the preceding message untouched.
    #[test]
    fn header_validation_precedes_output() {
        let mut bytes = b"prefix".to_vec();
        let mut msg = MessageWriter::new(&mut bytes);
        for (kind, number, version, reference) in [
            ("HILONG7", 2, 1, 1),
            ("HIRMS", 0, 1, 1),
            ("HIRMS", 2, 1000, 1),
            ("HIRMS", 2, 2, 0),
            ("HIRMS", 2, 2, 1000),
        ] {
            assert!(matches!(
                msg.segment_with_reference(kind, number, version, reference),
                Err(WriteError::InvalidHeader)
            ));
        }
        assert_eq!(bytes, b"prefix");
    }
}
