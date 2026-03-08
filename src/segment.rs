//! Typed segment abstraction over raw wire format data.

use crate::wire::{ParseError, RawDeg, RawSegment};

/// A parsed FinTS segment with typed header access.
///
/// Wraps a [`RawSegment`] and provides convenience methods for accessing the segment header
/// (type, number, version, reference) and individual data elements.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Segment {
    /// The underlying raw segment data.
    raw: RawSegment,
}

impl Segment {
    /// Creates a segment from raw wire format data.
    ///
    /// Validates that the segment has a properly formed header: first DEG with at least 3 DEs
    /// where the segment type is valid UTF-8 and segment number/version are valid integers.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::InvalidSegmentHeader`] if the header DEG is missing or malformed.
    pub fn from_raw(raw: RawSegment) -> Result<Self, ParseError> {
        let header = raw.0.first().ok_or(ParseError::InvalidSegmentHeader)?;
        if header.0.len() < 3 {
            return Err(ParseError::InvalidSegmentHeader);
        }
        std::str::from_utf8(&header.0[0].0).map_err(|_| ParseError::InvalidSegmentHeader)?;
        parse_u16(&header.0[1].0).ok_or(ParseError::InvalidSegmentHeader)?;
        parse_u16(&header.0[2].0).ok_or(ParseError::InvalidSegmentHeader)?;
        Ok(Self { raw })
    }

    /// Returns the segment type identifier (e.g., "HNHBK", "HIRMG").
    pub fn seg_type(&self) -> &str {
        std::str::from_utf8(&self.raw.0[0].0[0].0).expect("validated in from_raw")
    }

    /// Returns the segment number within the message.
    pub fn seg_num(&self) -> u16 {
        parse_u16(&self.raw.0[0].0[1].0).expect("validated in from_raw")
    }

    /// Returns the segment version.
    pub fn version(&self) -> u16 {
        parse_u16(&self.raw.0[0].0[2].0).expect("validated in from_raw")
    }

    /// Returns the reference segment number, if present.
    pub fn reference(&self) -> Option<u16> {
        self.raw.0[0].0.get(3).and_then(|de| parse_u16(&de.0))
    }

    /// Returns the data element group at the given index, if present.
    pub fn deg(&self, index: usize) -> Option<&RawDeg> {
        self.raw.0.get(index)
    }

    /// Returns the bytes of a specific data element within a DEG.
    pub fn de(&self, deg: usize, de: usize) -> Option<&[u8]> {
        self.raw.0.get(deg)?.0.get(de).map(|d| d.0.as_slice())
    }
}

/// Parses bytes as a u16.
fn parse_u16(bytes: &[u8]) -> Option<u16> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::Segment;
    use crate::wire::{ParseError, RawDe, RawDeg, RawSegment};

    fn raw_seg(degs: &[&[&[u8]]]) -> RawSegment {
        RawSegment(
            degs.iter()
                .map(|des| RawDeg(des.iter().map(|d| RawDe(d.to_vec())).collect()))
                .collect(),
        )
    }

    #[test]
    fn extracts_header_fields() {
        let raw = raw_seg(&[&[b"HNHBK", b"1", b"3"], &[b"000000000123"]]);
        let seg = Segment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.seg_type(), "HNHBK");
        assert_eq!(seg.seg_num(), 1);
        assert_eq!(seg.version(), 3);
        assert_eq!(seg.reference(), None);
    }

    #[test]
    fn extracts_optional_reference() {
        let raw = raw_seg(&[&[b"HIRMS", b"3", b"2", b"2"]]);
        let seg = Segment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.seg_type(), "HIRMS");
        assert_eq!(seg.reference(), Some(2));
    }

    #[test]
    fn error_on_missing_header() {
        let raw = RawSegment(vec![]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidSegmentHeader)
        );
    }

    #[test]
    fn error_on_incomplete_header() {
        let raw = raw_seg(&[&[b"HNHBK", b"1"]]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidSegmentHeader)
        );
    }

    #[test]
    fn error_on_invalid_seg_num() {
        let raw = raw_seg(&[&[b"HNHBK", b"abc", b"3"]]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidSegmentHeader)
        );
    }

    #[test]
    fn error_on_invalid_version() {
        let raw = raw_seg(&[&[b"HNHBK", b"1", b""]]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidSegmentHeader)
        );
    }

    #[test]
    fn accesses_deg_and_de() {
        let raw = raw_seg(&[&[b"SEG", b"1", b"1"], &[b"foo", b"bar"], &[b"baz"]]);
        let seg = Segment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.de(1, 0), Some(b"foo".as_slice()));
        assert_eq!(seg.de(1, 1), Some(b"bar".as_slice()));
        assert_eq!(seg.de(2, 0), Some(b"baz".as_slice()));
        assert_eq!(seg.de(3, 0), None);
    }
}
