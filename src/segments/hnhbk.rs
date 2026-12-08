//! Message header segment (`HNHBK`).

use crate::{
    segments::{Segment, SegmentPayload},
    wire::writer::{MessageWriter, SegmentWriter, WireText, WriteError},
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
    ) -> Result<Segment<Self>, WriteError> {
        let placeholder = Self {
            message_size: 0,
            hbci_version: 300,
            dialog_id: dialog_id.into(),
            message_number,
            reference_message: None,
        };
        let mut seg = Segment::new(1, placeholder);
        let mut buf = Vec::new();
        seg.write_to(&mut MessageWriter::new(&mut buf))?;
        let len = buf
            .len()
            .checked_add(body_len)
            .ok_or(WriteError::MessageTooLarge)?;
        seg.inner.message_size = u32::try_from(len).map_err(|_| WriteError::MessageTooLarge)?;
        Ok(seg)
    }
}

impl SegmentPayload for Hnhbk {
    const TYPE: &'static str = "HNHBK";
    const VERSION: u16 = 3;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        let size_str = format!("{:012}", self.message_size);
        seg.deg().de(WireText::an(&size_str)?);
        seg.deg().de(self.hbci_version);
        seg.deg().de(WireText::an(&self.dialog_id)?);
        seg.deg().de(self.message_number);
        if let Some((msg_num, dialog_id)) = &self.reference_message {
            seg.deg().de(WireText::an(dialog_id)?).de(*msg_num);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Hnhbk;
    use crate::wire::{
        parse_segments,
        writer::{MessageWriter, WriteError},
    };

    #[test]
    fn serializes_to_wire_format() {
        let header = Hnhbk::new("0", 1, 100).expect("valid header");
        let mut buf = Vec::new();
        header
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write header");
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNHBK:1:3+"));
        assert!(wire.contains("+300+0+1'"));
    }

    #[test]
    fn round_trip() {
        let header = Hnhbk::new("0", 1, 0).expect("valid header");
        let mut buf = Vec::new();
        header
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write header");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNHBK");
        assert_eq!(segments[0].0[0].0[1].0, b"1");
        assert_eq!(segments[0].0[0].0[2].0, b"3");
    }

    #[test]
    fn with_reference_message() {
        let mut header = Hnhbk::new("12345", 2, 0).expect("valid header");
        header.inner.reference_message = Some((1, "12345".to_owned()));
        let mut buf = Vec::new();
        header
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write header");
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+12345:1'"));
    }

    /// Rejects totals outside the header size type, including arithmetic overflow.
    #[test]
    fn oversized_body_is_rejected() {
        for len in [u32::MAX as usize, usize::MAX] {
            assert_eq!(
                Hnhbk::new("0", 1, len).expect_err("oversized body"),
                WriteError::MessageTooLarge
            );
        }
    }

    #[test]
    fn message_size_matches_actual_length() {
        let body = b"HNVSK:998:3+dummy'HNHBS:5:1+1'";
        let header = Hnhbk::new(" Gr\u{fc}n+ ", 1, body.len()).expect("valid header");

        let mut message = Vec::new();
        header
            .write_to(&mut MessageWriter::new(&mut message))
            .expect("write header");
        assert!(message.ends_with(b"+Gr\xfcn?++1'"));
        message.extend_from_slice(body);

        assert_eq!(message.len(), header.inner.message_size as usize);
    }
}
