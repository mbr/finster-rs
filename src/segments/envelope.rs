//! Message envelope segments (`HNHBK`, `HNHBS`).
//!
//! Every FinTS message begins with `HNHBK` (header) and ends with `HNHBS` (trailer). These
//! segments frame the message and provide routing/sequencing information.

use crate::{
    segments::{Segment, SegmentPayload},
    wire::{RawDe, RawDeg},
};

/// Message header payload (`HNHBK` version 3).
///
/// Contains message metadata including total size, protocol version, dialog identifier, and
/// message sequence number. Must be the first segment in every FinTS message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnhbk {
    /// Total message size in bytes, zero-padded to 12 digits.
    pub message_size: u32,
    /// HBCI/FinTS version (300 for FinTS 3.0).
    pub hbci_version: u16,
    /// Dialog identifier ("0" for initialization, then bank-assigned).
    pub dialog_id: String,
    /// Message sequence number within the dialog.
    pub message_number: u16,
    /// Optional reference to a previous message (message number, dialog ID).
    pub reference_message: Option<(u16, String)>,
}

impl Hnhbk {
    /// Creates a new message header as segment 1.
    ///
    /// The `body_len` is the serialized length of all segments following this header (`HNVSK`,
    /// `HNVSD`, `HNHBS`). The total message size is computed automatically.
    ///
    /// The `dialog_id` should be `"0"` for the first message, then use the bank-assigned ID.
    pub fn new<T: Into<String>>(
        dialog_id: T,
        message_number: u16,
        body_len: usize,
    ) -> Segment<Self> {
        let placeholder = Self {
            message_size: 0,
            hbci_version: 300,
            dialog_id: dialog_id.into(),
            message_number,
            reference_message: None,
        };
        let seg = Segment::new(1, placeholder);
        let mut buf = Vec::new();
        seg.write(&mut buf);

        Segment::new(
            1,
            Self {
                message_size: (buf.len() + body_len) as u32,
                ..seg.inner
            },
        )
    }
}

impl SegmentPayload for Hnhbk {
    const TYPE: &'static str = "HNHBK";
    const VERSION: u16 = 3;

    fn to_degs(&self) -> Vec<RawDeg> {
        let size_str = format!("{:012}", self.message_size);
        let mut degs = vec![
            RawDeg(vec![RawDe(size_str.into_bytes())]),
            RawDeg(vec![RawDe(self.hbci_version.to_string().into_bytes())]),
            RawDeg(vec![RawDe(self.dialog_id.as_bytes().to_vec())]),
            RawDeg(vec![RawDe(self.message_number.to_string().into_bytes())]),
        ];

        if let Some((ref_num, ref_dialog)) = &self.reference_message {
            degs.push(RawDeg(vec![
                RawDe(ref_dialog.as_bytes().to_vec()),
                RawDe(ref_num.to_string().into_bytes()),
            ]));
        }

        degs
    }
}

/// Message trailer payload (`HNHBS` version 1).
///
/// Must be the last segment in every FinTS message. The message number must match the
/// corresponding `HNHBK`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnhbs {
    /// Message sequence number (must match `HNHBK`).
    pub message_number: u16,
}

impl Hnhbs {
    /// Creates a new message trailer payload.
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
    use super::{Hnhbk, Hnhbs};
    use crate::{segments::Segment, wire::parse_segments};

    #[test]
    fn hnhbk_serializes_to_wire_format() {
        let header = Hnhbk::new("0", 1, 0);
        let mut buf = Vec::new();
        header.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNHBK:1:3+"));
        assert!(wire.contains("+300+0+1'"));
    }

    #[test]
    fn hnhbk_with_reference_message() {
        let mut header = Hnhbk::new("ABC123", 2, 0);
        header.inner.reference_message = Some((1, "ABC123".to_owned()));
        let mut buf = Vec::new();
        header.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+ABC123:1'"));
    }

    #[test]
    fn hnhbk_round_trip() {
        let header = Hnhbk::new("DIALOG1", 3, 100);
        let mut buf = Vec::new();
        header.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBK");
        assert_eq!(segments[0].0[3].0[0].0, b"DIALOG1");
        assert_eq!(segments[0].0[4].0[0].0, b"3");
    }

    #[test]
    fn hnhbs_serializes_to_wire_format() {
        let trailer = Segment::new(5, Hnhbs::new(1));
        let mut buf = Vec::new();
        trailer.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert_eq!(wire, "HNHBS:5:1+1'");
    }

    #[test]
    fn hnhbs_round_trip() {
        let trailer = Segment::new(4, Hnhbs::new(2));
        let mut buf = Vec::new();
        trailer.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBS");
        assert_eq!(segments[0].0[0].0[1].0, b"4");
        assert_eq!(segments[0].0[1].0[0].0, b"2");
    }

    #[test]
    fn message_size_matches_actual_length() {
        let body = b"HNHBS:2:1+1'";
        let header = Hnhbk::new("0", 1, body.len());
        let mut full_msg = Vec::new();
        header.write(&mut full_msg);
        full_msg.extend_from_slice(body);
        assert_eq!(full_msg.len(), header.inner.message_size as usize);
    }
}
