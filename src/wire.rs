//! Wire format parsing and serialization for FinTS messages.
//!
//! FinTS uses a text-based delimiter scheme with escape sequences and inline binary data.
//! This module provides raw types representing the parsed structure, as well as
//! [`ParsedSegment`] for typed header access.

use thiserror::Error;
use tinystr::TinyStr8;

/// Maximum allowed length for binary data in bytes (100 MB).
pub const MAX_BINARY_LENGTH: usize = 100 * 1024 * 1024;

/// A raw data element containing uninterpreted bytes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RawDe(pub Vec<u8>);

impl RawDe {
    /// Writes bytes, escaping `+`, `:`, `'`, `?` with a `?` prefix.
    pub fn write_escaped(&self, out: &mut Vec<u8>) {
        for &b in &self.0 {
            match b {
                b'+' | b':' | b'\'' | b'?' => {
                    out.push(b'?');
                    out.push(b);
                }
                _ => out.push(b),
            }
        }
    }

    /// Writes bytes with `@NNN@` binary prefix (no escaping).
    pub fn write_binary(&self, out: &mut Vec<u8>) {
        out.push(b'@');
        out.extend_from_slice(self.0.len().to_string().as_bytes());
        out.push(b'@');
        out.extend_from_slice(&self.0);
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

    /// Segment type is missing or not valid ASCII.
    #[error("invalid or missing segment type")]
    InvalidOrMissingSegmentType,

    /// Segment number is missing or not a valid integer.
    #[error("invalid or missing segment number")]
    InvalidOrMissingSegmentNumber,

    /// Segment version is missing or not a valid integer.
    #[error("invalid or missing segment version")]
    InvalidOrMissingSegmentVersion,

    /// Input contains data after the last segment terminator.
    #[error("trailing data after last segment")]
    TrailingData,
}

/// Parses raw FinTS wire format into segments.
///
/// Interprets the delimiter scheme (`'` for segment end, `+` for DEG separator, `:` for DE
/// separator), handles escape sequences (`?x`), and extracts inline binary data (`@NNN@...`).
///
/// # Errors
///
/// Returns an error if the input contains malformed escape sequences or binary data.
pub fn parse_segments(input: &[u8]) -> Result<Vec<RawSegment>, ParseError> {
    let mut segments = Vec::new();
    let mut current_segment = RawSegment::default();
    let mut current_deg = RawDeg::default();
    let mut current_de = RawDe::default();

    // Pushes current DE to current DEG only if it has content or if the DEG already has elements.
    // This ensures `++` produces an empty DEG rather than a DEG with one empty DE.
    let finalize_de = |deg: &mut RawDeg, de: &mut RawDe| {
        if !de.0.is_empty() || !deg.0.is_empty() {
            deg.0.push(std::mem::take(de));
        }
    };

    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'\'' => {
                finalize_de(&mut current_deg, &mut current_de);
                current_segment.0.push(std::mem::take(&mut current_deg));
                segments.push(std::mem::take(&mut current_segment));
                i += 1;
            }
            b'+' => {
                finalize_de(&mut current_deg, &mut current_de);
                current_segment.0.push(std::mem::take(&mut current_deg));
                i += 1;
            }
            b':' => {
                current_deg.0.push(std::mem::take(&mut current_de));
                i += 1;
            }
            b'?' => {
                i += 1;
                if i >= input.len() {
                    return Err(ParseError::UnterminatedEscape);
                }
                current_de.0.push(input[i]);
                i += 1;
            }
            b'@' => {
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
                if i + length > input.len() {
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

    if !current_de.0.is_empty() || !current_deg.0.is_empty() || !current_segment.0.is_empty() {
        return Err(ParseError::TrailingData);
    }

    Ok(segments)
}

/// Serializes multiple segments to wire format bytes.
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
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedSegment {
    /// Segment type identifier (e.g., "HNHBK", "HIRMG").
    seg_type: TinyStr8,
    /// Segment number within the message.
    seg_num: u16,
    /// Segment version.
    version: u16,
    /// Reference to another segment, if present.
    reference: Option<u16>,
    /// Data element groups following the header.
    data: Vec<RawDeg>,
}

impl ParsedSegment {
    /// Creates a segment from raw wire format data.
    ///
    /// Parses the header (first DEG) which must contain at least segment type, number, and
    /// version. An optional fourth element is parsed as a reference to another segment.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::InvalidSegmentHeader`] if the header DEG is missing or malformed.
    pub fn from_raw(raw: RawSegment) -> Result<Self, ParseError> {
        let mut degs = raw.0.into_iter();
        let header = degs.next().ok_or(ParseError::MissingSegmentHeader)?;
        let mut fields = header.0.into_iter();
        let seg_type = fields
            .next()
            .and_then(|de| TinyStr8::try_from_utf8(&de.0).ok())
            .ok_or(ParseError::InvalidOrMissingSegmentType)?;
        let seg_num = fields
            .next()
            .and_then(|de| parse_u16(&de.0))
            .ok_or(ParseError::InvalidOrMissingSegmentNumber)?;
        let version = fields
            .next()
            .and_then(|de| parse_u16(&de.0))
            .ok_or(ParseError::InvalidOrMissingSegmentVersion)?;
        let reference = fields.next().and_then(|de| parse_u16(&de.0));
        let data = degs.collect();
        Ok(Self {
            seg_type,
            seg_num,
            version,
            reference,
            data,
        })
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

    /// Returns the bytes of a data element (0-indexed DEGs after header).
    pub fn de(&self, deg: usize, de: usize) -> Option<&[u8]> {
        self.data.get(deg)?.0.get(de).map(|d| d.0.as_slice())
    }
}

/// Parses bytes as a u16.
fn parse_u16(bytes: &[u8]) -> Option<u16> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{ParseError, ParsedSegment, RawSegment, parse_segments, serialize_segments};

    #[test]
    fn parses_simple_segment() {
        let input = b"HNHBK:1:3+data'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(
            result,
            vec![RawSegment::from_slices(&[
                &[b"HNHBK", b"1", b"3"],
                &[b"data"]
            ])]
        );
    }

    #[test]
    fn handles_escaped_delimiters() {
        let input = b"a?+b?:c?'d??e'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a+b:c'd?e"]])]);
    }

    #[test]
    fn parses_binary_data() {
        let input = b"prefix+@5@hello+suffix'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(
            result,
            vec![RawSegment::from_slices(&[
                &[b"prefix"],
                &[b"hello"],
                &[b"suffix"]
            ])]
        );
    }

    #[test]
    fn binary_data_preserves_delimiters() {
        let input = b"@7@a+b:c'd'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a+b:c'd"]])]);
    }

    #[test]
    fn error_on_unterminated_escape() {
        let input = b"abc?";
        let result = parse_segments(input);
        assert_eq!(result, Err(ParseError::UnterminatedEscape));
    }

    #[test]
    fn error_on_invalid_binary_length() {
        let input = b"@12x@data'";
        let result = parse_segments(input);
        assert_eq!(result, Err(ParseError::InvalidBinaryLength));
    }

    #[test]
    fn error_on_unterminated_binary_length() {
        let input = b"@123";
        let result = parse_segments(input);
        assert_eq!(result, Err(ParseError::UnterminatedBinaryLength));
    }

    #[test]
    fn error_on_truncated_binary_data() {
        let input = b"@10@hello";
        let result = parse_segments(input);
        assert_eq!(
            result,
            Err(ParseError::TruncatedBinaryData {
                expected: 10,
                got: 5
            })
        );
    }

    #[test]
    fn parses_multiple_segments() {
        let input = b"SEG1:1:2'SEG2:3:4+data'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(
            result,
            vec![
                RawSegment::from_slices(&[&[b"SEG1", b"1", b"2"]]),
                RawSegment::from_slices(&[&[b"SEG2", b"3", b"4"], &[b"data"]]),
            ]
        );
    }

    #[test]
    fn handles_empty_elements() {
        let input = b"a::b++c'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(
            result,
            vec![RawSegment::from_slices(&[&[b"a", b"", b"b"], &[], &[b"c"]])]
        );
    }

    #[test]
    fn parses_zero_length_binary() {
        let input = b"a:@0@'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a", b""]])]);
    }

    #[test]
    fn error_on_empty_binary_length() {
        let input = b"@@'";
        let result = parse_segments(input);
        assert_eq!(result, Err(ParseError::InvalidBinaryLength));
    }

    #[test]
    fn error_on_trailing_data() {
        let input = b"SEG:1:1'trailing";
        let result = parse_segments(input);
        assert_eq!(result, Err(ParseError::TrailingData));
    }

    #[test]
    fn preserves_trailing_empty_de() {
        let input = b"a:+'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a", b""], &[]])]);
    }

    #[test]
    fn leading_colon_produces_two_empty_des() {
        let input = b":+'";
        let result = parse_segments(input).expect("parse failed");
        assert_eq!(result, vec![RawSegment::from_slices(&[&[b"", b""], &[]])]);
    }

    #[test]
    fn error_on_binary_data_too_large() {
        let input = b"@104857601@";
        let result = parse_segments(input);
        assert_eq!(result, Err(ParseError::BinaryDataTooLarge));
    }

    #[test]
    fn serialize_simple_segment() {
        let segments = vec![RawSegment::from_slices(&[
            &[b"HNHBK", b"1", b"3"],
            &[b"data"],
        ])];
        assert_eq!(serialize_segments(&segments), b"HNHBK:1:3+data'");
    }

    #[test]
    fn serialize_escapes_metacharacters() {
        let segments = vec![RawSegment::from_slices(&[&[b"a+b:c'd?e"]])];
        assert_eq!(serialize_segments(&segments), b"a?+b?:c?'d??e'");
    }

    #[test]
    fn serialize_empty_elements() {
        let segments = vec![RawSegment::from_slices(&[&[b"a", b"", b"b"], &[], &[b"c"]])];
        assert_eq!(serialize_segments(&segments), b"a::b++c'");
    }

    #[test]
    fn serialize_trailing_empty_de() {
        let segments = vec![RawSegment::from_slices(&[&[b"a", b""], &[]])];
        assert_eq!(serialize_segments(&segments), b"a:+'");
    }

    #[test]
    fn serialize_leading_empty_des() {
        let segments = vec![RawSegment::from_slices(&[&[b"", b""], &[]])];
        assert_eq!(serialize_segments(&segments), b":+'");
    }

    #[test]
    fn serialize_multiple_segments() {
        let segments = vec![
            RawSegment::from_slices(&[&[b"SEG1", b"1", b"2"]]),
            RawSegment::from_slices(&[&[b"SEG2", b"3", b"4"], &[b"data"]]),
        ];
        assert_eq!(serialize_segments(&segments), b"SEG1:1:2'SEG2:3:4+data'");
    }

    #[test]
    fn write_binary_format() {
        use super::RawDe;

        let de = RawDe::from_slice(b"hello");
        let mut out = Vec::new();
        de.write_binary(&mut out);
        assert_eq!(out, b"@5@hello");

        let de_with_delims = RawDe::from_slice(b"a+b:c'd");
        let mut out = Vec::new();
        de_with_delims.write_binary(&mut out);
        assert_eq!(out, b"@7@a+b:c'd");
    }

    #[test]
    fn round_trip_preserves_structure() {
        for input in [
            &b"HNHBK:1:3+data'"[..],
            b"a?+b?:c?'d??e'",
            b"a::b++c'",
            b"SEG1:1:2'SEG2:3:4+data'",
        ] {
            let parsed = parse_segments(input).expect("parse failed");
            let serialized = serialize_segments(&parsed);
            assert_eq!(serialized, input);
            let reparsed = parse_segments(&serialized).expect("reparse failed");
            assert_eq!(reparsed, parsed);
        }
    }

    #[test]
    fn round_trip_binary_produces_escaped() {
        let input = b"@7@a+b:c'd'";
        let parsed = parse_segments(input).expect("parse failed");
        let serialized = serialize_segments(&parsed);
        assert_eq!(serialized, b"a?+b?:c?'d'");
        let reparsed = parse_segments(&serialized).expect("reparse failed");
        assert_eq!(reparsed, parsed);
    }

    #[test]
    fn parsed_segment_extracts_header_fields() {
        let raw = RawSegment::from_slices(&[&[b"HNHBK", b"1", b"3"], &[b"000000000123"]]);
        let seg = ParsedSegment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.seg_type(), "HNHBK");
        assert_eq!(seg.seg_num(), 1);
        assert_eq!(seg.version(), 3);
        assert_eq!(seg.reference(), None);
    }

    #[test]
    fn parsed_segment_extracts_optional_reference() {
        let raw = RawSegment::from_slices(&[&[b"HIRMS", b"3", b"2", b"2"]]);
        let seg = ParsedSegment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.seg_type(), "HIRMS");
        assert_eq!(seg.reference(), Some(2));
    }

    #[test]
    fn parsed_segment_error_on_missing_header() {
        let raw = RawSegment(vec![]);
        assert_eq!(
            ParsedSegment::from_raw(raw),
            Err(ParseError::MissingSegmentHeader)
        );
    }

    #[test]
    fn parsed_segment_error_on_incomplete_header() {
        let raw = RawSegment::from_slices(&[&[b"HNHBK", b"1"]]);
        assert_eq!(
            ParsedSegment::from_raw(raw),
            Err(ParseError::InvalidOrMissingSegmentVersion)
        );
    }

    #[test]
    fn parsed_segment_error_on_invalid_seg_num() {
        let raw = RawSegment::from_slices(&[&[b"HNHBK", b"abc", b"3"]]);
        assert_eq!(
            ParsedSegment::from_raw(raw),
            Err(ParseError::InvalidOrMissingSegmentNumber)
        );
    }

    #[test]
    fn parsed_segment_error_on_invalid_version() {
        let raw = RawSegment::from_slices(&[&[b"HNHBK", b"1", b""]]);
        assert_eq!(
            ParsedSegment::from_raw(raw),
            Err(ParseError::InvalidOrMissingSegmentVersion)
        );
    }

    #[test]
    fn parsed_segment_accesses_deg_and_de() {
        let raw = RawSegment::from_slices(&[&[b"SEG", b"1", b"1"], &[b"foo", b"bar"], &[b"baz"]]);
        let seg = ParsedSegment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.de(0, 0), Some(b"foo".as_slice()));
        assert_eq!(seg.de(0, 1), Some(b"bar".as_slice()));
        assert_eq!(seg.de(1, 0), Some(b"baz".as_slice()));
        assert_eq!(seg.de(2, 0), None);
    }
}
