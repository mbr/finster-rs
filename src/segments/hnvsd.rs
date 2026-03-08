//! Encrypted data container segment (`HNVSD`).

use crate::{
    segments::{Segment, SegmentPayload},
    wire::{RawDe, RawDeg},
};

/// Encrypted data container payload (`HNVSD` version 1).
///
/// Contains the serialized inner segments as binary data. Overrides [`SegmentPayload::write()`]
/// to use binary format (`@NNN@`) rather than escaped text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnvsd {
    /// Serialized inner segments.
    inner_data: Vec<u8>,
}

impl Hnvsd {
    /// Creates an encrypted data container with the given inner segments.
    pub fn new(seg_num: u16, inner_data: Vec<u8>) -> Segment<Self> {
        Segment::new(seg_num, Self { inner_data })
    }

    /// Returns the inner data bytes.
    pub fn inner_data(&self) -> &[u8] {
        &self.inner_data
    }
}

impl SegmentPayload for Hnvsd {
    const TYPE: &'static str = "HNVSD";
    const VERSION: u16 = 1;

    fn to_degs(&self) -> Vec<RawDeg> {
        vec![RawDeg(vec![RawDe(self.inner_data.clone())])]
    }

    fn write(&self, seg_num: u16, out: &mut Vec<u8>) {
        out.extend_from_slice(Self::TYPE.as_bytes());
        out.push(b':');
        out.extend_from_slice(seg_num.to_string().as_bytes());
        out.push(b':');
        out.extend_from_slice(Self::VERSION.to_string().as_bytes());
        out.push(b'+');

        out.push(b'@');
        out.extend_from_slice(self.inner_data.len().to_string().as_bytes());
        out.push(b'@');
        out.extend_from_slice(&self.inner_data);

        out.push(b'\'');
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::Hnvsd;
    use crate::{
        segments::{hnsha::Hnsha, hnshk::Hnshk, hnvsk::Hnvsk},
        wire::parse_segments,
    };

    #[test]
    fn uses_binary_format() {
        let inner = b"HNSHK:2:4+stuff'";
        let container = Hnvsd::new(999, inner.to_vec());
        let mut buf = Vec::new();
        container.write(&mut buf);
        let wire = String::from_utf8_lossy(&buf);
        assert!(wire.starts_with("HNVSD:999:1+@16@"));
        assert!(wire.ends_with("'"));
    }

    #[test]
    fn preserves_inner_delimiters() {
        let inner = b"TEST:1:2+a+b'";
        let container = Hnvsd::new(999, inner.to_vec());
        let mut buf = Vec::new();
        container.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[1].0[0].0, inner.as_slice());
    }

    #[test]
    fn complete_security_envelope() {
        let dt = date(2024, 3, 1).at(12, 0, 0, 0);
        let hnshk = Hnshk::one_step(2, "SECREF", 1, "12345678", "user", "0", dt);
        let hnsha = Hnsha::pin_only(3, "SECREF", "mypin");

        let mut inner = Vec::new();
        hnshk.write(&mut inner);
        hnsha.write(&mut inner);

        let hnvsk = Hnvsk::pin_tan("12345678", "user", "0", dt);
        let hnvsd = Hnvsd::new(999, inner);

        let mut msg = Vec::new();
        hnvsk.write(&mut msg);
        hnvsd.write(&mut msg);

        let segments = parse_segments(&msg).expect("parse succeeds");
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].0[0].0[0].0, b"HNVSK");
        assert_eq!(segments[1].0[0].0[0].0, b"HNVSD");

        let inner_data = &segments[1].0[1].0[0].0;
        let inner_segments = parse_segments(inner_data).expect("parse inner");
        assert_eq!(inner_segments.len(), 2);
        assert_eq!(inner_segments[0].0[0].0[0].0, b"HNSHK");
        assert_eq!(inner_segments[1].0[0].0[0].0, b"HNSHA");
    }
}
