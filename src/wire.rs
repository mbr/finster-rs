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

// --- Writer infrastructure ---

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
    fn write_deg(&self, deg: &mut DegWriter);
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

impl WriteDe for str {
    fn write_de(&self, out: &mut Vec<u8>) {
        write_escaped(self.as_bytes(), out);
    }
}

impl WriteDe for String {
    fn write_de(&self, out: &mut Vec<u8>) {
        write_escaped(self.as_bytes(), out);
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

/// Writes bytes with escaping for `+`, `:`, `'`, and `?`.
fn write_escaped(data: &[u8], out: &mut Vec<u8>) {
    for &b in data {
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
fn write_binary(data: &[u8], out: &mut Vec<u8>) {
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
    pub fn segment(&mut self, seg_type: &str, seg_num: u16, version: u16) -> SegmentWriter<'_> {
        self.out.extend_from_slice(seg_type.as_bytes());
        self.out.push(b':');
        let mut buf = itoa::Buffer::new();
        self.out.extend_from_slice(buf.format(seg_num).as_bytes());
        self.out.push(b':');
        self.out.extend_from_slice(buf.format(version).as_bytes());
        SegmentWriter { out: self.out }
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

    /// Writes a complete DEG using a [`WriteDeg`] implementor.
    pub fn write_deg<T: WriteDeg>(&mut self, value: &T) {
        value.write_deg(&mut self.deg());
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
mod tests;
