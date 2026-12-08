//! Message trailer segment (`HNHBS`).

use crate::{
    segments::{SegmentPayload, hnhbk::message_number},
    wire::writer::{SegmentWriter, WriteError},
};

/// Message trailer payload (`HNHBS` version 1).
///
/// Every FinTS message ends with this segment. It contains the message number, which must match
/// the number in the corresponding `HNHBK` header.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnhbs {
    /// Message number (must match HNHBK).
    pub message_number: u16,
}

impl Hnhbs {
    /// Creates a new message trailer.
    pub fn new(message_number: u16) -> Self {
        Self { message_number }
    }
}

impl SegmentPayload for Hnhbs {
    const TYPE: &'static str = "HNHBS";
    const VERSION: u16 = 1;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        seg.deg().de(message_number(self.message_number)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Hnhbs;
    use crate::{
        segments::Segment,
        wire::{parse_segments, writer::MessageWriter},
    };

    #[test]
    fn serializes_to_wire_format() {
        let trailer = Segment::new(4, Hnhbs::new(2));
        let mut buf = Vec::new();
        trailer
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write trailer");
        assert_eq!(buf, b"HNHBS:4:1+2'");
    }

    #[test]
    fn round_trip() {
        let trailer = Segment::new(4, Hnhbs::new(2));
        let mut buf = Vec::new();
        trailer
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write trailer");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBS");
        assert_eq!(segments[0].0[1].0[0].0, b"2");
    }
}
