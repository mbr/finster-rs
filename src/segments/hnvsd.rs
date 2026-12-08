//! Encrypted data container segment (`HNVSD`).

use sec::Secret;

use crate::{
    segments::{Segment, SegmentPayload},
    wire::writer::{SegmentWriter, WriteError},
};

/// Encrypted data container payload (`HNVSD` version 1).
///
/// Contains the serialized inner segments as binary data. Uses binary format (`@NNN@`) rather
/// than escaped text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnvsd {
    /// Serialized inner segments, which can contain a plaintext PIN and TAN.
    inner_data: Secret<Vec<u8>>,
}

impl Hnvsd {
    /// Wraps pre-serialized inner segments without inspecting their contents.
    ///
    /// The caller supplies segment number 999 and at least one inner segment.
    pub fn new(seg_num: u16, inner_data: Vec<u8>) -> Segment<Self> {
        Segment::new(
            seg_num,
            Self {
                inner_data: Secret::new(inner_data),
            },
        )
    }

    /// Returns the inner data bytes.
    pub fn inner_data(&self) -> &[u8] {
        self.inner_data.reveal()
    }
}

impl SegmentPayload for Hnvsd {
    const TYPE: &'static str = "HNVSD";
    const VERSION: u16 = 1;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.inner_data().is_empty() {
            return Err(WriteError::InvalidField("encrypted data"));
        }
        seg.deg().de_binary(self.inner_data());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::Hnvsd;
    use crate::{
        segments::{hnsha::Hnsha, hnshk::Hnshk, hnvsk::Hnvsk},
        wire::{parse_segments, writer::MessageWriter},
    };

    #[test]
    fn uses_binary_format() {
        let inner = b"\x00\xff@'?:+";
        let container = Hnvsd::new(999, inner.to_vec());
        let mut buf = Vec::new();
        container
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write container");
        assert_eq!(buf, b"HNVSD:999:1+@7@\x00\xff@'?:+'");
    }

    /// Checks that credential bytes affect the wire payload but not debug output.
    #[test]
    fn redacts_inner_credentials_without_changing_wire_data() {
        let inner = b"HNSHA:3:2+REF++testpin:123456'";
        let container = Hnvsd::new(999, inner.to_vec());
        let other = Hnvsd::new(999, b"HNSHA:3:2+REF++another:654321'".to_vec());
        assert_eq!(format!("{container:?}"), format!("{other:?}"));

        let mut buf = Vec::new();
        container
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write container");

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
        let mut inner_msg = MessageWriter::new(&mut inner);
        hnshk
            .write_to(&mut inner_msg)
            .expect("write signature header");
        hnsha
            .write_to(&mut inner_msg)
            .expect("write signature footer");

        let hnvsk = Hnvsk::pin_tan("12345678", "user", "0", dt);
        let hnvsd = Hnvsd::new(999, inner);

        let mut msg_buf = Vec::new();
        let mut msg = MessageWriter::new(&mut msg_buf);
        hnvsk.write_to(&mut msg).expect("write encryption header");
        hnvsd.write_to(&mut msg).expect("write container");

        let segments = parse_segments(&msg_buf).expect("parse succeeds");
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
