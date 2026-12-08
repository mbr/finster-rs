//! Processing preparation segment (`HKVVB`).

use crate::{
    segments::SegmentPayload,
    wire::writer::{SegmentWriter, WireText, WriteError},
};

/// Dialog language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    /// Bank's standard language (code "0").
    Standard,
    /// German (code "1").
    German,
    /// English (code "2").
    English,
    /// French (code "3").
    French,
}

impl Language {
    /// Returns the FinTS code for this language.
    fn code(self) -> u16 {
        match self {
            Self::Standard => 0,
            Self::German => 1,
            Self::English => 2,
            Self::French => 3,
        }
    }
}

/// Processing preparation payload (`HKVVB` version 3).
///
/// Specifies cached parameter versions and product identification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkvvb {
    /// Cached BPD version (0 = fetch new).
    pub bpd_version: u16,
    /// Cached UPD version (0 = fetch new).
    pub upd_version: u16,
    /// Dialog language.
    pub language: Language,
    /// Product name (registered with ZKA).
    pub product_name: String,
    /// Product version.
    pub product_version: String,
}

impl Hkvvb {
    /// Creates a processing preparation payload requesting fresh BPD/UPD.
    pub fn new<T, U>(product_name: T, product_version: U) -> Self
    where
        T: Into<String>,
        U: Into<String>,
    {
        Self {
            bpd_version: 0,
            upd_version: 0,
            language: Language::Standard,
            product_name: product_name.into(),
            product_version: product_version.into(),
        }
    }
}

impl SegmentPayload for Hkvvb {
    const TYPE: &'static str = "HKVVB";
    const VERSION: u16 = 3;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.bpd_version > 999 {
            return Err(WriteError::InvalidField("bpd_version"));
        }
        if self.upd_version > 999 {
            return Err(WriteError::InvalidField("upd_version"));
        }
        seg.deg().de(self.bpd_version);
        seg.deg().de(self.upd_version);
        seg.deg().de(self.language.code());
        seg.deg().de(WireText::an_required(
            &self.product_name,
            25,
            "product_name",
        )?);
        seg.deg().de(WireText::an_required(
            &self.product_version,
            5,
            "product_version",
        )?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Hkvvb;
    use crate::{
        segments::Segment,
        wire::{
            parse_segments,
            writer::{MessageWriter, WriteError},
        },
    };

    /// Encodes product metadata as Latin-1 and quotes syntax characters.
    #[test]
    fn serializes_to_wire_format() {
        let vvb = Segment::new(4, Hkvvb::new("Pr\u{fc}f+?", "1:2@'"));
        let mut buf = Vec::new();
        vvb.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write preparation");
        assert_eq!(buf, b"HKVVB:4:3+0+0+0+Pr\xfcf?+??+1?:2?@?''");
    }

    /// Leaves previous segments intact if product metadata contains a newline.
    #[test]
    fn rejects_invalid_version_without_appending() {
        let vvb = Segment::new(4, Hkvvb::new("finster", "1\n2"));
        let mut buf = b"HKSYN:3:3+0'".to_vec();
        assert_eq!(
            vvb.write_to(&mut MessageWriter::new(&mut buf)),
            Err(WriteError::InvalidCharacter)
        );
        assert_eq!(buf, b"HKSYN:3:3+0'");
    }

    #[test]
    fn round_trip() {
        let vvb = Segment::new(4, Hkvvb::new("finster", "0.1.0"));
        let mut buf = Vec::new();
        vvb.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write preparation");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HKVVB");
        assert_eq!(segments[0].0[3].0[0].0, b"0");
    }
}
