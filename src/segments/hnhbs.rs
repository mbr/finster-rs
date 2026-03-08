//! Message trailer segment (`HNHBS`).

use crate::{
    segments::SegmentPayload,
    wire::{RawDe, RawDeg},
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

    fn to_degs(&self) -> Vec<RawDeg> {
        vec![RawDeg(vec![RawDe(
            self.message_number.to_string().into_bytes(),
        )])]
    }
}

#[cfg(test)]
mod tests {
    use super::Hnhbs;
    use crate::{segments::Segment, wire::parse_segments};

    #[test]
    fn serializes_to_wire_format() {
        let trailer = Segment::new(4, Hnhbs::new(2));
        let mut buf = Vec::new();
        trailer.write(&mut buf);
        assert_eq!(buf, b"HNHBS:4:1+2'");
    }

    #[test]
    fn round_trip() {
        let trailer = Segment::new(4, Hnhbs::new(2));
        let mut buf = Vec::new();
        trailer.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBS");
        assert_eq!(segments[0].0[1].0[0].0, b"2");
    }
}
