//! Identification segment (`HKIDN`).

use crate::{
    field::CountryCode,
    segments::{SegmentPayload, shared::write_bank_id},
    wire::writer::{SegmentWriter, WireText, WriteError},
};

/// Identification payload (`HKIDN` version 2).
///
/// Identifies the customer at the start of a dialog with a German bank.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkidn {
    /// Country code (280 for Germany).
    pub country: CountryCode,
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
    /// Creates an identification payload for a German bank.
    pub fn new<T, U, V>(bank_code: T, customer_id: U, system_id: V) -> Self
    where
        T: Into<String>,
        U: Into<String>,
        V: Into<String>,
    {
        Self {
            country: CountryCode::GERMANY,
            bank_code: bank_code.into(),
            customer_id: customer_id.into(),
            system_id: system_id.into(),
            system_id_status: 1,
        }
    }
}

impl SegmentPayload for Hkidn {
    const TYPE: &'static str = "HKIDN";
    const VERSION: u16 = 2;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.system_id_status > 1 {
            return Err(WriteError::InvalidField("system_id_status"));
        }
        write_bank_id(&mut seg.deg(), self.country, &self.bank_code)?;
        seg.deg()
            .de(WireText::an_required(&self.customer_id, 30, "customer_id")?);
        seg.deg()
            .de(WireText::an_required(&self.system_id, 30, "system_id")?);
        seg.deg().de(u16::from(self.system_id_status));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Hkidn;
    use crate::{
        segments::Segment,
        wire::{
            parse_segments,
            writer::{MessageWriter, WriteError},
        },
    };

    /// Encodes Latin-1 and quotes syntax in individual identification fields.
    #[test]
    fn serializes_to_wire_format() {
        let idn = Segment::new(3, Hkidn::new("01234567", "J\u{f6}rg+?", "@'"));
        let mut buf = Vec::new();
        idn.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write identification");
        assert_eq!(buf, b"HKIDN:3:2+280:01234567+J\xf6rg?+??+?@?'+1'");
    }

    /// Leaves previous segments intact if the system ID cannot be encoded.
    #[test]
    fn rejects_invalid_system_id_without_appending() {
        let idn = Segment::new(3, Hkidn::new("12345678", "user", "bad\u{20ac}"));
        let mut buf = b"HKSYN:2:3+0'".to_vec();
        assert_eq!(
            idn.write_to(&mut MessageWriter::new(&mut buf)),
            Err(WriteError::InvalidCharacter)
        );
        assert_eq!(buf, b"HKSYN:2:3+0'");
    }

    #[test]
    fn round_trip() {
        let idn = Segment::new(3, Hkidn::new("12345678", "testuser", "0"));
        let mut buf = Vec::new();
        idn.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write identification");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HKIDN");
        assert_eq!(segments[0].0[1].0[0].0, b"280");
        assert_eq!(segments[0].0[1].0[1].0, b"12345678");
    }
}
