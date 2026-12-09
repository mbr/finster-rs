//! Wire format parsing and serialization for FinTS messages.
//!
//! FinTS uses a text-based delimiter scheme with escape sequences and inline binary data.
//! This module provides raw types representing the parsed structure, as well as
//! [`ParsedSegment`] for typed header access.
//!
//! The grammar is FinTS 3.0 Formals H.1. [`parse_segments`] preserves field positions,
//! including unshortened optional tails. Nested groups have no extra delimiter, so
//! only a segment schema can recover their logical grouping. [`crate::parse_message`]
//! also checks the common segment header (Formals A, B.5.1 and G); it does not
//! validate complete message envelopes, dialog state, or version-specific bodies.
//!
//! Raw elements contain payload bytes, not their original text/binary notation.
//! Use the original input for signature verification (C.2), not reserialized bytes.
//! Use [`writer::WireText`] for outbound FinTS text and [`writer::DegWriter::de_binary`]
//! for transparent data (B.3.4). The read-side binary size cap is a local resource
//! limit, not the bank's negotiated maximum message size.

use thiserror::Error;

use crate::segments::{DecodeError, SegmentPayload, SerdeSegmentPayload, accepts_header};

pub mod writer;

/// Maximum allowed length for binary data in bytes (100 MB).
pub const MAX_BINARY_LENGTH: usize = 100 * 1024 * 1024;

/// A raw data element containing uninterpreted bytes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RawDe(pub Vec<u8>);

impl RawDe {
    /// Writes the bytes as a non-binary data element, escaping syntax characters.
    pub fn write_escaped(&self, out: &mut Vec<u8>) {
        writer::write_escaped(&self.0, out);
    }

    /// Writes bytes with `@NNN@` binary prefix (no escaping).
    pub fn write_binary(&self, out: &mut Vec<u8>) {
        writer::write_binary(&self.0, out);
    }
}

#[cfg(test)]
impl RawDe {
    /// Creates a data element from a byte slice (for tests).
    pub fn from_slice(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }
}

/// A raw data element group containing one or more data elements.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RawDeg(pub Vec<RawDe>);

impl RawDeg {
    /// Writes DEs separated by `:`, using escaped mode.
    pub fn write(&self, out: &mut Vec<u8>) {
        for (i, de) in self.0.iter().enumerate() {
            if i > 0 {
                out.push(b':');
            }
            de.write_escaped(out);
        }
    }
}

#[cfg(test)]
impl RawDeg {
    /// Creates a DEG from nested byte slices (for tests).
    pub fn from_slices(des: &[&[u8]]) -> Self {
        Self(des.iter().map(|d| RawDe::from_slice(d)).collect())
    }
}

/// A raw segment containing one or more data element groups.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RawSegment(pub Vec<RawDeg>);

impl RawSegment {
    /// Writes DEGs separated by `+`, terminated by `'`.
    pub fn write(&self, out: &mut Vec<u8>) {
        for (i, deg) in self.0.iter().enumerate() {
            if i > 0 {
                out.push(b'+');
            }
            deg.write(out);
        }
        out.push(b'\'');
    }
}

#[cfg(test)]
impl RawSegment {
    /// Creates a segment from nested byte slices (for tests).
    pub fn from_slices(degs: &[&[&[u8]]]) -> Self {
        Self(degs.iter().map(|des| RawDeg::from_slices(des)).collect())
    }
}

/// Errors that can occur during wire format parsing.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum ParseError {
    /// Escape character `?` at end of input without a following byte.
    #[error("escape character at end of input")]
    UnterminatedEscape,

    /// Escape character precedes a byte other than a FinTS syntax character.
    #[error("escape before non-syntax byte")]
    InvalidEscape,

    /// Binary data shares an element with text or another binary value.
    #[error("binary value must occupy an entire data element")]
    MixedBinaryElement,

    /// Binary length prefix contains non-digit characters or overflows.
    #[error("invalid binary length")]
    InvalidBinaryLength,

    /// Binary data exceeds [`MAX_BINARY_LENGTH`].
    #[error("binary data exceeds maximum allowed length")]
    BinaryDataTooLarge,

    /// Binary length prefix not terminated by `@`.
    #[error("binary length not terminated by '@'")]
    UnterminatedBinaryLength,

    /// Binary data truncated before the declared length was read.
    #[error("binary data truncated: expected {expected} bytes, got {got}")]
    TruncatedBinaryData {
        /// Number of bytes declared in the length prefix.
        expected: usize,
        /// Number of bytes actually available.
        got: usize,
    },

    /// Segment is missing a header DEG.
    #[error("missing segment header")]
    MissingSegmentHeader,

    /// A transmitted header field uses binary rather than text encoding.
    #[error("binary field in segment header")]
    BinarySegmentHeaderField,

    /// Segment type is missing or not a valid segment identifier.
    #[error("invalid or missing segment type")]
    InvalidOrMissingSegmentType,

    /// Segment number is missing or not a valid integer.
    #[error("invalid or missing segment number")]
    InvalidOrMissingSegmentNumber,

    /// Segment version is missing or not a valid integer.
    #[error("invalid or missing segment version")]
    InvalidOrMissingSegmentVersion,

    /// A populated reference field is not a valid segment number.
    #[error("invalid reference segment number")]
    InvalidSegmentReference,

    /// The segment header contains more than four fields.
    #[error("unexpected field after segment reference")]
    UnexpectedSegmentHeaderField,

    /// Input contains data after the last segment terminator.
    #[error("trailing data after last segment")]
    TrailingData,
}

/// Parses raw FinTS wire format into segments.
///
/// Interprets the delimiter scheme (`'` for segment end, `+` for DEG separator, `:` for DE
/// separator), releases escaped syntax characters, and extracts binary DEs
/// (`@NNN@...`). Keeps explicit omission positions without inferring absent ones.
///
/// # Errors
///
/// Returns an error on malformed escapes, binary elements or unterminated segments.
pub fn parse_segments(input: &[u8]) -> Result<Vec<RawSegment>, ParseError> {
    lex_segments(input, HeaderMode::Untyped, |segment, _| Ok(segment))
}

/// Determines whether the lexer must enforce the header's text-only encoding.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum HeaderMode {
    /// Treat every group as raw data.
    Untyped,
    /// Require the first group in each segment to contain only text fields.
    Text,
}

/// Splits segments and records body fields with binary framing in typed mode.
pub(crate) fn lex_segments<T>(
    input: &[u8],
    header: HeaderMode,
    finish: impl Fn(RawSegment, Vec<(usize, usize)>) -> Result<T, ParseError>,
) -> Result<Vec<T>, ParseError> {
    let mut segments = Vec::new();
    let mut binary_fields = Vec::new();
    let mut current_segment = RawSegment::default();
    let mut current_deg = RawDeg::default();
    let mut current_de = RawDe::default();

    let mut binary = false;

    let mut i = 0;
    while i < input.len() {
        match input[i] {
            separator @ (b'\'' | b'+') => {
                // `++` omits a group, but `+@0@+` supplies one empty element.
                if binary || !current_de.0.is_empty() || !current_deg.0.is_empty() {
                    current_deg.0.push(std::mem::take(&mut current_de));
                }
                binary = false;
                current_segment.0.push(std::mem::take(&mut current_deg));
                if separator == b'\'' {
                    segments.push(finish(
                        std::mem::take(&mut current_segment),
                        std::mem::take(&mut binary_fields),
                    )?);
                }
                i += 1;
            }
            b':' => {
                binary = false;
                current_deg.0.push(std::mem::take(&mut current_de));
                i += 1;
            }
            _ if binary => return Err(ParseError::MixedBinaryElement),
            b'?' => {
                i += 1;
                if i >= input.len() {
                    return Err(ParseError::UnterminatedEscape);
                }
                if !matches!(input[i], b'+' | b':' | b'\'' | b'?' | b'@') {
                    return Err(ParseError::InvalidEscape);
                }
                current_de.0.push(input[i]);
                i += 1;
            }
            b'@' => {
                if header == HeaderMode::Text && current_segment.0.is_empty() {
                    return Err(ParseError::BinarySegmentHeaderField);
                }
                if !current_de.0.is_empty() {
                    return Err(ParseError::MixedBinaryElement);
                }
                if header == HeaderMode::Text {
                    binary_fields.push((current_segment.0.len() - 1, current_deg.0.len()));
                }
                binary = true;
                i += 1;
                let start = i;
                while i < input.len() && input[i] != b'@' {
                    if !input[i].is_ascii_digit() {
                        return Err(ParseError::InvalidBinaryLength);
                    }
                    i += 1;
                }
                if i >= input.len() {
                    return Err(ParseError::UnterminatedBinaryLength);
                }
                let length_str =
                    std::str::from_utf8(&input[start..i]).expect("validated as ASCII digits");
                let length: usize = length_str
                    .parse()
                    .map_err(|_| ParseError::InvalidBinaryLength)?;
                if length > MAX_BINARY_LENGTH {
                    return Err(ParseError::BinaryDataTooLarge);
                }
                i += 1; // skip closing @
                if length > input.len() - i {
                    return Err(ParseError::TruncatedBinaryData {
                        expected: length,
                        got: input.len() - i,
                    });
                }
                current_de.0.extend_from_slice(&input[i..i + length]);
                i += length;
            }
            b => {
                current_de.0.push(b);
                i += 1;
            }
        }
    }

    if binary
        || !current_de.0.is_empty()
        || !current_deg.0.is_empty()
        || !current_segment.0.is_empty()
    {
        return Err(ParseError::TrailingData);
    }

    Ok(segments)
}

/// Serializes segments as escaped bytes, retaining explicit omission delimiters.
///
/// Raw DEs do not retain their binary tag. In particular, a standalone empty
/// binary DE serializes like an omitted group. Use [`RawDe::write_binary`] when
/// the schema specifies a binary DE.
pub fn serialize_segments(segments: &[RawSegment]) -> Vec<u8> {
    let mut out = Vec::new();
    for segment in segments {
        segment.write(&mut out);
    }
    out
}

/// A parsed FinTS segment with typed header fields.
///
/// The header (segment type, number, version, optional reference) is parsed and stored directly.
/// Data element groups following the header are accessible via [`Self::deg`] and [`Self::de`].
#[derive(Clone, Eq, PartialEq)]
pub struct ParsedSegment {
    /// Segment type identifier (e.g., "HNHBK", "HIRMG").
    seg_type: String,
    /// Segment number within the message.
    seg_num: u16,
    /// Segment version.
    version: u16,
    /// Reference to another segment, if present.
    reference: Option<u16>,
    /// Data element groups following the header.
    data: Vec<RawDeg>,
    /// Binary body field positions in wire order, excluding the common header.
    binary_fields: Vec<(usize, usize)>,
}

impl std::fmt::Debug for ParsedSegment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedSegment")
            .field("seg_type", &self.seg_type)
            .field("seg_num", &self.seg_num)
            .field("version", &self.version)
            .field("reference", &self.reference)
            .finish_non_exhaustive()
    }
}

impl ParsedSegment {
    /// Creates a segment from raw wire format data.
    ///
    /// The first DEG contains the identifier, number, version and optional
    /// reference. An omitted or empty fourth field denotes no reference.
    /// Numbering across a message and sender-specific reference rules require
    /// message context and are not checked here. Raw elements do not retain
    /// binary tags, so this method checks field values but cannot check their
    /// original encoding. Use [`crate::parse_message`] for transmitted bytes.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if the header DEG is missing or malformed.
    pub fn from_raw(raw: RawSegment) -> Result<Self, ParseError> {
        Self::from_wire(raw, Vec::new())
    }

    /// Decodes the common header, retaining known binary field positions.
    pub(crate) fn from_wire(
        raw: RawSegment,
        binary_fields: Vec<(usize, usize)>,
    ) -> Result<Self, ParseError> {
        let mut degs = raw.0.into_iter();
        let header = degs.next().ok_or(ParseError::MissingSegmentHeader)?;
        let mut fields = header.0.into_iter();
        let seg_type = fields
            .next()
            .filter(|de| de.0.len() <= 6)
            .map(|de| de.0.into_iter().map(char::from).collect::<String>())
            .ok_or(ParseError::InvalidOrMissingSegmentType)?;
        let seg_num = fields
            .next()
            .and_then(|de| parse_header_num(&de.0))
            .ok_or(ParseError::InvalidOrMissingSegmentNumber)?;
        let version = fields
            .next()
            .and_then(|de| parse_header_num(&de.0))
            .ok_or(ParseError::InvalidOrMissingSegmentVersion)?;
        let reference = fields
            .next()
            .filter(|de| !de.0.is_empty())
            .map(|de| parse_header_num(&de.0).ok_or(ParseError::InvalidSegmentReference))
            .transpose()?;
        if fields.next().is_some() {
            return Err(ParseError::UnexpectedSegmentHeaderField);
        }
        validate_segment_header(seg_type.as_str(), seg_num, version, reference)?;
        let data = degs.collect();
        Ok(Self {
            seg_type,
            seg_num,
            version,
            reference,
            data,
            binary_fields,
        })
    }

    /// Decodes this segment as `T` without reparsing its bytes.
    ///
    /// The ID and version must match exactly. The decoder is selected by the
    /// caller; unrelated and unknown segment types need not be decoded.
    ///
    /// ```
    /// use finster::{administration::envelope::Hnhbs1, parse_message};
    ///
    /// let segments = parse_message(b"HNHBS:4:1+2'")?;
    /// let trailer = segments[0].decode_as::<Hnhbs1>()?;
    /// assert_eq!(trailer.message_number, 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn decode_as<T: SegmentPayload>(&self) -> Result<T, DecodeError<T::DecodeError>> {
        if self.seg_type() != T::TYPE || self.version() != T::VERSION {
            return Err(DecodeError::WrongLayout {
                expected_id: T::TYPE,
                expected_version: T::VERSION,
                actual_id: self.seg_type.clone(),
                actual_version: self.version(),
            });
        }
        T::decode_body(self).map_err(DecodeError::Payload)
    }

    /// Validates the requested layout's ID, version, number and reference policy,
    /// then decodes its Serde body using the original binary framing metadata.
    /// Unlike [`crate::serde::de::from_body`], this also binds header fields for
    /// layouts that expose them on the decoded value.
    pub fn decode_serde_as<T: SerdeSegmentPayload>(&self) -> Result<T, crate::serde::Error> {
        if self.seg_type() != T::TYPE || self.version() != T::VERSION {
            return Err(crate::serde::Error::Invalid("unexpected segment layout"));
        }
        if !accepts_header::<T>(self.seg_num(), self.reference()) {
            return Err(crate::serde::Error::Invalid("invalid segment header"));
        }
        T::decode_serde_body(self)
    }

    /// Returns the segment type identifier (e.g., "HNHBK", "HIRMG").
    pub fn seg_type(&self) -> &str {
        self.seg_type.as_str()
    }

    /// Returns the segment number within the message.
    pub fn seg_num(&self) -> u16 {
        self.seg_num
    }

    /// Returns the segment version.
    pub fn version(&self) -> u16 {
        self.version
    }

    /// Returns the reference segment number, if present.
    pub fn reference(&self) -> Option<u16> {
        self.reference
    }

    /// Returns a data element group by index (0 = first DEG after header).
    pub fn deg(&self, index: usize) -> Option<&RawDeg> {
        self.data.get(index)
    }

    /// Tests whether a body field used binary framing in the parsed message.
    ///
    /// Returns false for absent fields and for segments built via [`Self::from_raw`],
    /// which has no framing information.
    pub fn is_binary(&self, deg: usize, de: usize) -> bool {
        self.binary_fields.binary_search(&(deg, de)).is_ok()
    }

    /// Returns the bytes of a data element (0-indexed DEGs after header).
    pub fn de(&self, deg: usize, de: usize) -> Option<&[u8]> {
        self.data.get(deg)?.0.get(de).map(|d| d.0.as_slice())
    }
}

/// Checks the fields common to incoming and outgoing segment headers.
fn validate_segment_header(
    seg_type: &str,
    seg_num: u16,
    version: u16,
    reference: Option<u16>,
) -> Result<(), ParseError> {
    // A reserves the first byte; G requires uppercase `an ..6`, not a
    // registry lookup. A Latin-1 character occupies one unescaped wire byte.
    if !seg_type.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
        || seg_type.chars().count() > 6
        || seg_type.ends_with(' ')
        || seg_type.chars().any(char::is_lowercase)
        || writer::WireText::an(seg_type).is_err()
    {
        return Err(ParseError::InvalidOrMissingSegmentType);
    }
    if !(1..=999).contains(&seg_num) {
        return Err(ParseError::InvalidOrMissingSegmentNumber);
    }
    if version > 999 {
        return Err(ParseError::InvalidOrMissingSegmentVersion);
    }
    if reference.is_some_and(|n| !(1..=999).contains(&n)) {
        return Err(ParseError::InvalidSegmentReference);
    }
    Ok(())
}

/// Parses a header field of format `num ..3` (Formals B.4.1 and G).
fn parse_header_num(bytes: &[u8]) -> Option<u16> {
    if !(1..=3).contains(&bytes.len()) || (bytes.len() > 1 && bytes[0] == b'0') {
        return None;
    }
    bytes.iter().try_fold(0, |n, &b| {
        b.is_ascii_digit().then(|| n * 10 + u16::from(b - b'0'))
    })
}

#[cfg(test)]
mod header_tests;

#[cfg(test)]
mod tests;
