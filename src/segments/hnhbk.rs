//! Message header segment (`HNHBK`).

use crate::{
    segments::{Segment, SegmentPayload},
    wire::{RawDe, RawDeg},
};

/// Message header payload (`HNHBK` version 3).
///
/// Every FinTS message begins with this segment. It specifies the total message size, protocol
/// version, dialog identifier, and message sequence number. The segment number is always 1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnhbk {
    /// Total message size in bytes (including this header).
    pub message_size: u32,
    /// HBCI/FinTS version (300 = FinTS 3.0).
    pub hbci_version: u16,
    /// Dialog identifier. Use "0" for the first message; the bank assigns an ID for subsequent
    /// messages.
    pub dialog_id: String,
    /// Message number within the dialog (starts at 1).
    pub message_number: u16,
    /// Optional reference to a previous message (message number, dialog ID).
    pub reference_message: Option<(u16, String)>,
}

impl Hnhbk {
    /// Creates a new message header as segment 1.
    ///
    /// The `body_len` should be the total size of all segments following this header (HNVSK,
    /// HNVSD, HNHBS). The total message size is computed automatically.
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
        if let Some((msg_num, dialog_id)) = &self.reference_message {
            degs.push(RawDeg(vec![
                RawDe(dialog_id.as_bytes().to_vec()),
                RawDe(msg_num.to_string().into_bytes()),
            ]));
        }
        degs
    }
}

#[cfg(test)]
mod tests {
    use super::Hnhbk;
    use crate::wire::parse_segments;

    #[test]
    fn serializes_to_wire_format() {
        let header = Hnhbk::new("0", 1, 100);
        let mut buf = Vec::new();
        header.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNHBK:1:3+"));
        assert!(wire.contains("+300+0+1'"));
    }

    #[test]
    fn round_trip() {
        let header = Hnhbk::new("0", 1, 0);
        let mut buf = Vec::new();
        header.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBK");
        assert_eq!(segments[0].0[0].0[1].0, b"1");
        assert_eq!(segments[0].0[0].0[2].0, b"3");
    }

    #[test]
    fn with_reference_message() {
        let mut header = Hnhbk::new("12345", 2, 0);
        header.inner.reference_message = Some((1, "12345".to_owned()));
        let mut buf = Vec::new();
        header.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+12345:1'"));
    }

    #[test]
    fn message_size_matches_actual_length() {
        let body = b"HNVSK:998:3+dummy'HNHBS:5:1+1'";
        let header = Hnhbk::new("0", 1, body.len());

        let mut message = Vec::new();
        header.write(&mut message);
        message.extend_from_slice(body);

        assert_eq!(message.len(), header.inner.message_size as usize);
    }
}
