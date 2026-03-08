//! Typed segment abstraction over raw wire format data.

use tinystr::TinyStr8;

use crate::wire::{ParseError, RawDeg, RawSegment};

/// A parsed FinTS segment with typed header fields.
///
/// The header (segment type, number, version, optional reference) is parsed and stored directly.
/// Data element groups following the header are accessible via [`Self::deg`] and [`Self::de`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Segment {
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

impl Segment {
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
            Err(ParseError::MissingSegmentHeader)
        );
    }

    #[test]
    fn error_on_incomplete_header() {
        let raw = raw_seg(&[&[b"HNHBK", b"1"]]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidOrMissingSegmentVersion)
        );
    }

    #[test]
    fn error_on_invalid_seg_num() {
        let raw = raw_seg(&[&[b"HNHBK", b"abc", b"3"]]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidOrMissingSegmentNumber)
        );
    }

    #[test]
    fn error_on_invalid_version() {
        let raw = raw_seg(&[&[b"HNHBK", b"1", b""]]);
        assert_eq!(
            Segment::from_raw(raw),
            Err(ParseError::InvalidOrMissingSegmentVersion)
        );
    }

    #[test]
    fn accesses_deg_and_de() {
        let raw = raw_seg(&[&[b"SEG", b"1", b"1"], &[b"foo", b"bar"], &[b"baz"]]);
        let seg = Segment::from_raw(raw).expect("valid segment");

        assert_eq!(seg.de(0, 0), Some(b"foo".as_slice()));
        assert_eq!(seg.de(0, 1), Some(b"bar".as_slice()));
        assert_eq!(seg.de(1, 0), Some(b"baz".as_slice()));
        assert_eq!(seg.de(2, 0), None);
    }
}
