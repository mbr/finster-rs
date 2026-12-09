//! Traits for writing and decoding concrete FinTS segments.
//!
//! Payload types implement [`SegmentPayload`] to provide type identifier, version, and
//! serialization. Wrap payloads in [`Segment`] to add a segment number and serialize via
//! [`Segment::write_to()`].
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

/// Segment payload with type identifier, version, and serialization support.
pub trait SegmentPayload {
    /// Segment type identifier (e.g., `"HNHBK"`).
    const TYPE: &'static str;

    /// Segment version number.
    const VERSION: u16;

    /// Writes the segment payload (DEGs after the header) to the writer.
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError>;
}

/// Decodes the fields of a specific segment ID and version.
///
/// Call [`ParsedSegment::decode_as`] to check the header before decoding.
pub trait DecodePayload: SegmentPayload + Sized {
    /// Validation error specific to this payload.
    type Error;

    /// Reads the fields after the caller has checked the ID and version.
    fn decode_body(segment: &ParsedSegment) -> Result<Self, Self::Error>;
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

    /// Writes the segment to the message writer.
    pub fn write_to(&self, msg: &mut MessageWriter) -> Result<(), WriteError> {
        let fixed_number = match T::TYPE {
            "HNHBK" => Some(1),
            "HNVSK" => Some(998),
            "HNVSD" => Some(999),
            _ => None,
        };
        if fixed_number.is_some_and(|number| self.seg_num != number) {
            return Err(WriteError::InvalidHeader);
        }
        msg.append_segment(T::TYPE, self.seg_num, T::VERSION, |seg| {
            self.inner.write(seg)
        })
    }
}
