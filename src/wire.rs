//! Wire format parsing and serialization for FinTS messages.
//!
//! [`crate::parse_message`] preserves field positions (FinTS 3.0 Formals H.1),
//! including unshortened optional tails. Nested groups have no extra delimiter,
//! so only a segment schema can recover their logical grouping. Parsing also
//! checks the common segment header (Formals A, B.5.1 and G); it does not
//! validate complete message envelopes, dialog state, or version-specific bodies.
//!
//! Use the original input for signature verification (C.2), not reserialized bytes.
//! Use [`writer::MessageWriter::write_payload`] to append a typed segment.
//! The read-side binary size cap is a local resource limit, not the bank's
//! negotiated maximum message size.

use thiserror::Error;

use crate::segments::{DecodeError, SegmentPayload, accepts_header};

pub mod writer;

/// Maximum allowed length for binary data in bytes (100 MB).
pub const MAX_BINARY_LENGTH: usize = 100 * 1024 * 1024;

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

/// Parses segment headers and bodies, retaining omissions and binary positions.
pub(crate) fn parse_message(input: &[u8]) -> Result<Vec<ParsedSegment>, ParseError> {
    let mut remaining = input;
    let mut segments = Vec::new();
    while !remaining.is_empty() {
        let start = input.len() - remaining.len();
        let segment = parse_segment(&mut remaining).inspect_err(|_| {
            tracing::debug!(
                segment_offset = start,
                parsed_segments = segments.len(),
                wire_bytes = input.len(),
                "invalid FinTS segment framing"
            );
        })?;
        segments.push(segment);
    }
    tracing::debug!(
        wire_bytes = input.len(),
        segments = segments.len(),
        "parsed FinTS frame"
    );
    Ok(segments)
}

/// Consumes the common header and all physical groups of one segment.
fn parse_segment(remaining: &mut &[u8]) -> Result<ParsedSegment, ParseError> {
    let mut data = Vec::new();
    let mut binary_fields = Vec::new();
    let (header, mut separator) = parse_group(remaining, None, &mut binary_fields)?;
    while separator == b'+' {
        let (group, end) = parse_group(remaining, Some(data.len()), &mut binary_fields)?;
        data.push(group);
        separator = end;
    }
    ParsedSegment::from_fields(header, data, binary_fields)
}

/// Consumes one group and its delimiter, rejecting binary fields in the header.
fn parse_group(
    input: &mut &[u8],
    body_index: Option<usize>,
    binary_fields: &mut Vec<(usize, usize)>,
) -> Result<(Vec<Vec<u8>>, u8), ParseError> {
    let mut group = Vec::new();
    let mut field = Vec::new();
    let mut binary = false;
    while let Some((&byte, rest)) = input.split_first() {
        *input = rest;
        match byte {
            b'\'' | b'+' => {
                // `++` omits a group, but `+@0@+` supplies one empty element.
                if binary || !field.is_empty() || !group.is_empty() {
                    group.push(field);
                }
                return Ok((group, byte));
            }
            b':' => {
                group.push(std::mem::take(&mut field));
                binary = false;
            }
            _ if binary => return Err(ParseError::MixedBinaryElement),
            b'?' => {
                let (&escaped, rest) = input.split_first().ok_or(ParseError::UnterminatedEscape)?;
                if !matches!(escaped, b'+' | b':' | b'\'' | b'?' | b'@') {
                    return Err(ParseError::InvalidEscape);
                }
                field.push(escaped);
                *input = rest;
            }
            b'@' => {
                let index = body_index.ok_or(ParseError::BinarySegmentHeaderField)?;
                if !field.is_empty() {
                    return Err(ParseError::MixedBinaryElement);
                }
                field = take_binary(input)?.to_vec();
                binary_fields.push((index, group.len()));
                binary = true;
            }
            b => field.push(b),
        }
    }
    Err(ParseError::TrailingData)
}

/// Reads the length and payload following a binary marker.
fn take_binary<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], ParseError> {
    let end = input
        .iter()
        .position(|b| !b.is_ascii_digit())
        .ok_or(ParseError::UnterminatedBinaryLength)?;
    if input[end] != b'@' {
        return Err(ParseError::InvalidBinaryLength);
    }
    let digits = std::str::from_utf8(&input[..end]).expect("validated as ASCII digits");
    let length: usize = digits
        .parse()
        .map_err(|_| ParseError::InvalidBinaryLength)?;
    if length > MAX_BINARY_LENGTH {
        return Err(ParseError::BinaryDataTooLarge);
    }
    let payload = &input[end + 1..];
    let (bytes, rest) =
        payload
            .split_at_checked(length)
            .ok_or(ParseError::TruncatedBinaryData {
                expected: length,
                got: payload.len(),
            })?;
    *input = rest;
    Ok(bytes)
}

/// A parsed FinTS segment with typed header fields.
///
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
    data: Vec<Vec<Vec<u8>>>,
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
    /// Decodes the common header and attaches the framed body.
    fn from_fields(
        header: Vec<Vec<u8>>,
        data: Vec<Vec<Vec<u8>>>,
        binary_fields: Vec<(usize, usize)>,
    ) -> Result<Self, ParseError> {
        let mut fields = header.into_iter();
        let seg_type = fields
            .next()
            .filter(|de| de.len() <= 6)
            .map(|de| de.into_iter().map(char::from).collect::<String>())
            .ok_or(ParseError::InvalidOrMissingSegmentType)?;
        let seg_num = fields
            .next()
            .and_then(|de| parse_header_num(&de))
            .ok_or(ParseError::InvalidOrMissingSegmentNumber)?;
        let version = fields
            .next()
            .and_then(|de| parse_header_num(&de))
            .ok_or(ParseError::InvalidOrMissingSegmentVersion)?;
        let reference = fields
            .next()
            .filter(|de| !de.is_empty())
            .map(|de| parse_header_num(&de).ok_or(ParseError::InvalidSegmentReference))
            .transpose()?;
        if fields.next().is_some() {
            return Err(ParseError::UnexpectedSegmentHeaderField);
        }
        validate_segment_header(seg_type.as_str(), seg_num, version, reference)?;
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
    /// The ID and version must match exactly. The layout's segment number and
    /// reference policy are checked before the body is deserialized.
    ///
    /// ```
    /// use finster::{segments::hn::Hnhbs1, parse_message};
    ///
    /// let segments = parse_message(b"HNHBS:4:1+2'")?;
    /// let trailer = segments[0].decode_as::<Hnhbs1>()?;
    /// assert_eq!(trailer.message_number, 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn decode_as<T: SegmentPayload>(&self) -> Result<T, DecodeError> {
        if self.seg_type() != T::TYPE || self.version() != T::VERSION {
            return Err(DecodeError::WrongLayout {
                expected_id: T::TYPE,
                expected_version: T::VERSION,
                actual_id: self.seg_type.clone(),
                actual_version: self.version(),
            });
        }
        if !accepts_header::<T>(self.seg_num(), self.reference()) {
            return Err(DecodeError::Payload(crate::serde::Error::Invalid(
                "invalid segment header",
            )));
        }
        let result = T::decode_body(self);
        tracing::debug!(
            segment_type = T::TYPE,
            version = T::VERSION,
            number = self.seg_num,
            reference = self.reference,
            groups = self.data.len(),
            binary_elements = self.binary_fields.len(),
            decoded = result.is_ok(),
            reason = result.as_ref().err().map(tracing::field::display),
            "interpreted FinTS segment"
        );
        result.map_err(DecodeError::Payload)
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
    pub fn deg(&self, index: usize) -> Option<&[Vec<u8>]> {
        self.data.get(index).map(Vec::as_slice)
    }

    /// Tests whether a body field used binary framing in the parsed message.
    pub fn is_binary(&self, deg: usize, de: usize) -> bool {
        self.binary_fields.binary_search(&(deg, de)).is_ok()
    }

    /// Returns the bytes of a data element (0-indexed DEGs after header).
    pub fn de(&self, deg: usize, de: usize) -> Option<&[u8]> {
        self.deg(deg)?.get(de).map(Vec::as_slice)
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
