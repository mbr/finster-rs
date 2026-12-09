//! Encoding and decoding for concrete FinTS segments.
//!
//! Use [`ParsedSegment::decode_as`] to read a [`SegmentPayload`] after checking
//! its ID and version. Wrap a payload in [`Segment`] to add a segment number
//! and serialize it via [`Segment::write_to`].
//!
//! See [`crate::administration`] for dialog initialization and message
//! boundaries, and [`crate::security::envelope`] for security payloads.

use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, SegmentWriter, WriteError},
};

mod administration;
pub mod hnsha;
mod pintan;
pub(crate) mod shared;

/// Encodes and decodes the body of one segment ID and version.
pub trait SegmentPayload: Sized {
    /// Validation error specific to this payload.
    type DecodeError;

    /// Segment type identifier (e.g., `"HNHBK"`).
    const TYPE: &'static str;

    /// Segment version number.
    const VERSION: u16;

    /// Checks the layout's reference policy, not the identity of the referenced segment.
    ///
    /// Most bank information layouts (`HI`) require a reference; other layouts
    /// normally forbid one. Override for exceptions, including optional references.
    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_some() == Self::TYPE.starts_with("HI")
    }

    /// Checks that header fields retained in this payload match the outgoing
    /// header. Bodies independent of their original header accept any binding.
    fn matches_header(&self, _number: u16, _reference: Option<u16>) -> bool {
        true
    }

    /// Writes the segment payload (DEGs after the header) to the writer.
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError>;

    /// Reads fields after [`ParsedSegment::decode_as`] checks the ID and version.
    fn decode_body(segment: &ParsedSegment) -> Result<Self, Self::DecodeError>;
}

/// Decodes a concrete payload after its header has been validated.
///
/// Ordinary deserializable bodies use the blanket implementation. A layout
/// carrying header fields in its Rust value can instead deserialize a body DTO
/// and take its number or reference directly from the parsed segment.
pub trait SerdeSegmentPayload: SegmentPayload {
    /// Reads the body, retaining header context for fields outside the body.
    fn decode_serde_body(segment: &ParsedSegment) -> Result<Self, crate::serde::Error>;
}

impl<T: SegmentPayload + ::serde::de::DeserializeOwned> SerdeSegmentPayload for T {
    fn decode_serde_body(segment: &ParsedSegment) -> Result<Self, crate::serde::Error> {
        crate::serde::de::from_body(segment)
    }
}

/// Checks layout-specific constraints in addition to the common wire grammar.
pub(crate) fn accepts_header<T: SegmentPayload>(number: u16, reference: Option<u16>) -> bool {
    accepts_number::<T>(number) && T::accepts_reference(reference)
}

/// Checks positions prescribed by the message and encryption envelope layouts.
fn accepts_number<T: SegmentPayload>(number: u16) -> bool {
    match T::TYPE {
        "HNHBK" => number == 1,
        "HNVSK" => number == 998,
        "HNVSD" => number == 999,
        _ => true,
    }
}

/// Explains why a parsed segment could not be read as the requested payload.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum DecodeError<E> {
    /// The transmitted segment ID or version differs from the requested one.
    #[error(
        "expected {expected_id} version {expected_version}, got {actual_id} version {actual_version}"
    )]
    WrongLayout {
        /// Requested segment identifier.
        expected_id: &'static str,
        /// Requested segment version.
        expected_version: u16,
        /// Received segment identifier.
        actual_id: String,
        /// Received segment version.
        actual_version: u16,
    },
    /// The matching layout rejected the segment's fields or reference.
    #[error("invalid segment payload: {0}")]
    Payload(#[source] E),
}

/// A segment with its position in the message.
///
/// Wraps a [`SegmentPayload`] with its segment number, enabling serialization to wire format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Segment<T> {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Segment payload.
    pub inner: T,
}

impl<T: SegmentPayload> Segment<T> {
    /// Creates a new segment with the given number and payload.
    pub fn new(seg_num: u16, inner: T) -> Self {
        Self { seg_num, inner }
    }

    /// Writes an unreferenced segment using the Serde body codec. Layouts
    /// requiring a reference must use [`MessageWriter::write_payload`] instead.
    pub fn write_serde_to(&self, msg: &mut MessageWriter) -> Result<(), WriteError>
    where
        T: ::serde::Serialize,
    {
        msg.write_payload(self.seg_num, None, &self.inner)
    }

    /// Writes a segment without a reference. This legacy builder checks fixed
    /// positions but not reference policy. Use the layout's referenced encoder
    /// for replies that require a reference.
    pub fn write_to(&self, msg: &mut MessageWriter) -> Result<(), WriteError> {
        if !accepts_number::<T>(self.seg_num) {
            return Err(WriteError::InvalidHeader);
        }
        msg.append_segment(T::TYPE, self.seg_num, T::VERSION, |seg| {
            self.inner.write(seg)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Segment;
    use crate::{
        administration::misc::Hksyn3,
        wire::writer::{MessageWriter, WriteError},
    };

    /// Encoding errors must not damage previously appended segments.
    #[test]
    fn serde_write_appends_only_complete_segments() {
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        Segment::new(4, Hksyn3 { mode: 1 })
            .write_serde_to(&mut writer)
            .expect("valid request");
        assert_eq!(
            writer.write_payload(5, Some(4), &Hksyn3 { mode: 0 }),
            Err(WriteError::InvalidHeader)
        );
        assert!(writer.write_payload(5, None, &Hksyn3 { mode: 3 }).is_err());
        assert_eq!(bytes, b"HKSYN:4:3+1'");
    }
}
