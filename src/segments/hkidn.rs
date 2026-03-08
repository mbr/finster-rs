//! Identification segment (`HKIDN`).

use crate::{
    segments::{Segment, SegmentPayload},
    wire::SegmentWriter,
};

/// Identification payload (`HKIDN` version 2).
///
/// Identifies the customer to the bank at the start of a dialog.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkidn {
    /// Country code (280 for Germany).
    pub country: String,
    /// Bank code (BLZ).
    pub bank_code: String,
    /// Customer identifier (login ID).
    pub customer_id: String,
    /// System identifier. Use "0" for first connection; bank assigns an ID to cache.
    pub system_id: String,
    /// System ID status: 0 = not required, 1 = required.
    pub system_id_status: u8,
}

impl Hkidn {
    /// Creates an identification segment for a German bank.
    pub fn new<T, U, V>(seg_num: u16, bank_code: T, customer_id: U, system_id: V) -> Segment<Self>
    where
        T: Into<String>,
        U: Into<String>,
        V: Into<String>,
    {
        Segment::new(
            seg_num,
            Self {
                country: "280".to_owned(),
                bank_code: bank_code.into(),
                customer_id: customer_id.into(),
                system_id: system_id.into(),
                system_id_status: 1,
            },
        )
    }
}

impl SegmentPayload for Hkidn {
    const TYPE: &'static str = "HKIDN";
    const VERSION: u16 = 2;

    fn write(&self, seg: &mut SegmentWriter) {
        seg.deg().de(&self.country).de(&self.bank_code);
        seg.deg().de(&self.customer_id);
        seg.deg().de(&self.system_id);
        seg.deg().de(self.system_id_status as u16);
    }
}

#[cfg(test)]
mod tests {
    use super::Hkidn;
    use crate::wire::{MessageWriter, parse_segments};

    #[test]
    fn serializes_to_wire_format() {
        let idn = Hkidn::new(3, "12345678", "testuser", "0");
        let mut buf = Vec::new();
        idn.write_to(&mut MessageWriter::new(&mut buf));
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert_eq!(wire, "HKIDN:3:2+280:12345678+testuser+0+1'");
    }

    #[test]
    fn round_trip() {
        let idn = Hkidn::new(3, "12345678", "testuser", "0");
        let mut buf = Vec::new();
        idn.write_to(&mut MessageWriter::new(&mut buf));

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HKIDN");
        assert_eq!(segments[0].0[1].0[0].0, b"280");
        assert_eq!(segments[0].0[1].0[1].0, b"12345678");
    }
}
