//! Message envelope segments (`HNHBK`, `HNHBS`).
//!
//! Every FinTS message begins with `HNHBK` (header) and ends with `HNHBS` (trailer). These
//! segments frame the message and provide routing/sequencing information.

use crate::wire::{RawDe, RawDeg, RawSegment};

/// Segment type identifier for message header.
pub const HNHBK_TYPE: &str = "HNHBK";

/// Segment version for `HNHBK`.
pub const HNHBK_VERSION: u16 = 3;

/// Segment type identifier for message trailer.
pub const HNHBS_TYPE: &str = "HNHBS";

/// Segment version for `HNHBS`.
pub const HNHBS_VERSION: u16 = 1;

/// Message header segment (`HNHBK` version 3).
///
/// Contains message metadata including total size, protocol version, dialog identifier, and
/// message sequence number. Must be the first segment in every FinTS message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnhbk {
    /// Segment number (always 1 for message header).
    pub seg_num: u16,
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
    /// Creates a new message header for dialog initialization.
    ///
    /// The `dialog_id` should be "0" for the first message, then use the bank-assigned ID.
    pub fn new<T: Into<String>>(dialog_id: T, message_number: u16) -> Self {
        Self {
            seg_num: 1,
            message_size: 0,
            hbci_version: 300,
            dialog_id: dialog_id.into(),
            message_number,
            reference_message: None,
        }
    }

    /// Sets the total message size.
    ///
    /// This must be called after serializing the rest of the message to determine the correct
    /// size.
    pub fn with_size(mut self, size: u32) -> Self {
        self.message_size = size;
        self
    }

    /// Serializes to a raw segment.
    pub fn to_raw(&self) -> RawSegment {
        let header = RawDeg(vec![
            RawDe(HNHBK_TYPE.as_bytes().to_vec()),
            RawDe(self.seg_num.to_string().into_bytes()),
            RawDe(HNHBK_VERSION.to_string().into_bytes()),
        ]);

        let size_str = format!("{:012}", self.message_size);
        let size_deg = RawDeg(vec![RawDe(size_str.into_bytes())]);

        let version_deg = RawDeg(vec![RawDe(self.hbci_version.to_string().into_bytes())]);

        let dialog_deg = RawDeg(vec![RawDe(self.dialog_id.as_bytes().to_vec())]);

        let msg_num_deg = RawDeg(vec![RawDe(self.message_number.to_string().into_bytes())]);

        let mut degs = vec![header, size_deg, version_deg, dialog_deg, msg_num_deg];

        if let Some((ref_num, ref_dialog)) = &self.reference_message {
            degs.push(RawDeg(vec![
                RawDe(ref_dialog.as_bytes().to_vec()),
                RawDe(ref_num.to_string().into_bytes()),
            ]));
        }

        RawSegment(degs)
    }

    /// Computes the message size given the body bytes.
    ///
    /// This calculates the total size by measuring a placeholder header, then returning the sum
    /// of header length and body length.
    pub fn compute_size(&self, body_len: usize) -> u32 {
        let placeholder = self.clone();
        let mut buf = Vec::new();
        placeholder.to_raw().write(&mut buf);
        (buf.len() + body_len) as u32
    }
}

/// Message trailer segment (`HNHBS` version 1).
///
/// Must be the last segment in every FinTS message. The message number must match the
/// corresponding `HNHBK`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnhbs {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Message sequence number (must match `HNHBK`).
    pub message_number: u16,
}

impl Hnhbs {
    /// Creates a new message trailer.
    pub fn new(seg_num: u16, message_number: u16) -> Self {
        Self {
            seg_num,
            message_number,
        }
    }

    /// Serializes to a raw segment.
    pub fn to_raw(&self) -> RawSegment {
        RawSegment(vec![
            RawDeg(vec![
                RawDe(HNHBS_TYPE.as_bytes().to_vec()),
                RawDe(self.seg_num.to_string().into_bytes()),
                RawDe(HNHBS_VERSION.to_string().into_bytes()),
            ]),
            RawDeg(vec![RawDe(self.message_number.to_string().into_bytes())]),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::{Hnhbk, Hnhbs};
    use crate::wire::parse_segments;

    #[test]
    fn hnhbk_serializes_to_wire_format() {
        let header = Hnhbk::new("0", 1).with_size(123);
        let mut buf = Vec::new();
        header.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNHBK:1:3+000000000123+300+0+1'"));
    }

    #[test]
    fn hnhbk_with_reference_message() {
        let mut header = Hnhbk::new("ABC123", 2);
        header.reference_message = Some((1, "ABC123".to_owned()));
        let mut buf = Vec::new();
        header.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+ABC123:1'"));
    }

    #[test]
    fn hnhbk_round_trip() {
        let header = Hnhbk::new("DIALOG1", 3).with_size(999);
        let mut buf = Vec::new();
        header.to_raw().write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBK");
        assert_eq!(segments[0].0[1].0[0].0, b"000000000999");
        assert_eq!(segments[0].0[3].0[0].0, b"DIALOG1");
        assert_eq!(segments[0].0[4].0[0].0, b"3");
    }

    #[test]
    fn hnhbs_serializes_to_wire_format() {
        let trailer = Hnhbs::new(5, 1);
        let mut buf = Vec::new();
        trailer.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert_eq!(wire, "HNHBS:5:1+1'");
    }

    #[test]
    fn hnhbs_round_trip() {
        let trailer = Hnhbs::new(4, 2);
        let mut buf = Vec::new();
        trailer.to_raw().write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBS");
        assert_eq!(segments[0].0[0].0[1].0, b"4");
        assert_eq!(segments[0].0[1].0[0].0, b"2");
    }

    #[test]
    fn compute_size_accounts_for_header_length() {
        let header = Hnhbk::new("0", 1);
        let body = b"HNHBS:2:1+1'";
        let size = header.compute_size(body.len());
        let final_header = header.with_size(size);
        let mut full_msg = Vec::new();
        final_header.to_raw().write(&mut full_msg);
        full_msg.extend_from_slice(body);
        assert_eq!(full_msg.len(), size as usize);
    }
}
