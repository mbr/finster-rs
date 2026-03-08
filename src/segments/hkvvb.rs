//! Processing preparation segment (`HKVVB`).

use crate::{
    segments::{Segment, SegmentPayload},
    wire::SegmentWriter,
};

/// Dialog language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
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
    /// Creates a processing preparation segment requesting fresh BPD/UPD.
    pub fn new<T, U>(seg_num: u16, product_name: T, product_version: U) -> Segment<Self>
    where
        T: Into<String>,
        U: Into<String>,
    {
        Segment::new(
            seg_num,
            Self {
                bpd_version: 0,
                upd_version: 0,
                language: Language::German,
                product_name: product_name.into(),
                product_version: product_version.into(),
            },
        )
    }
}

impl SegmentPayload for Hkvvb {
    const TYPE: &'static str = "HKVVB";
    const VERSION: u16 = 3;

    fn write(&self, seg: &mut SegmentWriter) {
        seg.deg().de(self.bpd_version);
        seg.deg().de(self.upd_version);
        seg.deg().de(self.language.code());
        seg.deg().de(&self.product_name);
        seg.deg().de(&self.product_version);
    }
}

#[cfg(test)]
mod tests {
    use super::Hkvvb;
    use crate::wire::{MessageWriter, parse_segments};

    #[test]
    fn serializes_to_wire_format() {
        let vvb = Hkvvb::new(4, "finster", "0.1.0");
        let mut buf = Vec::new();
        vvb.write_to(&mut MessageWriter::new(&mut buf));
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert_eq!(wire, "HKVVB:4:3+0+0+1+finster+0.1.0'");
    }

    #[test]
    fn round_trip() {
        let vvb = Hkvvb::new(4, "finster", "0.1.0");
        let mut buf = Vec::new();
        vvb.write_to(&mut MessageWriter::new(&mut buf));

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HKVVB");
        assert_eq!(segments[0].0[3].0[0].0, b"1");
    }
}
