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
    message_size: u64,
    /// Dialog identifier. Use "0" for the first message; the bank assigns an ID for subsequent
    /// messages.
    dialog_id: String,
    /// Message number within the dialog (starts at 1).
    message_number: u16,
    /// Optional reference to a previous message (message number, dialog ID).
    reference_message: Option<(u16, String)>,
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
        Self::build(dialog_id.into(), message_number, body_len, None)
    }

    /// Creates a bank reply header including the mandatory request reference.
    pub fn reply(
        dialog_id: impl Into<String>,
        message_number: u16,
        body_len: usize,
        request_dialog_id: impl Into<String>,
        request_number: u16,
    ) -> Result<Segment<Self>, WriteError> {
        Self::build(
            dialog_id.into(),
            message_number,
            body_len,
            Some((request_number, request_dialog_id.into())),
        )
    }

    /// Returns the declared length of the complete message in wire bytes.
    pub fn message_size(&self) -> u64 {
        self.message_size
    }

    /// Measures the encoded header with a fixed-width placeholder size.
    fn build(
        dialog_id: String,
        message_number: u16,
        body_len: usize,
        reference_message: Option<(u16, String)>,
    ) -> Result<Segment<Self>, WriteError> {
        let placeholder = Self {
            message_size: 0,
            dialog_id,
            message_number,
            reference_message,
        };
        let mut seg = Segment::new(1, placeholder);
        let mut buf = Vec::new();
        seg.write_to(&mut MessageWriter::new(&mut buf))?;
        let len = buf
            .len()
            .checked_add(body_len)
            .ok_or(WriteError::MessageTooLarge)?;
        let size = u64::try_from(len).map_err(|_| WriteError::MessageTooLarge)?;
        if size > 999_999_999_999 {
            return Err(WriteError::MessageTooLarge);
        }
        seg.inner.message_size = size;
        Ok(seg)
    }
}

impl SegmentPayload for Hnhbk {
    const TYPE: &'static str = "HNHBK";
    const VERSION: u16 = 3;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        let size_str = format!("{:012}", self.message_size);
        seg.deg().de(WireText::an(&size_str)?);
        seg.deg().de(300u16);
        seg.deg()
            .de(WireText::an_required(&self.dialog_id, 30, "dialog_id")?);
        seg.deg().de(message_number(self.message_number)?);
        if let Some((msg_num, dialog_id)) = &self.reference_message {
            seg.deg()
                .de(WireText::an_required(dialog_id, 30, "reference_dialog_id")?)
                .de(message_number(*msg_num)?);
        }
        Ok(())
    }
}

/// Validates the message number shared by header, reference, and trailer.
pub(super) fn message_number(number: u16) -> Result<u16, WriteError> {
    if !(1..=9999).contains(&number) {
        return Err(WriteError::InvalidField("message_number"));
    }
    Ok(number)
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
        let header = Hnhbk::reply("12345", 2, 0, "12345", 1).expect("valid header");
        let mut buf = Vec::new();
        header
            .write_to(&mut MessageWriter::new(&mut buf))
            .expect("write header");
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+12345:1'"));
    }

    /// Rejects totals outside the wire size or address space.
    #[test]
    fn oversized_body_is_rejected() {
        for len in [
            usize::try_from(999_999_999_999u64).unwrap_or(usize::MAX),
            usize::MAX,
        ] {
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
