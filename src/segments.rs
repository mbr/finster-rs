//! Encoding and decoding for concrete FinTS segments.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] to read a [`SegmentPayload`] after checking
//! its ID and version. Wrap a payload in [`Segment`] to add a segment number
//! and serialize it via [`Segment::write_to`].
//!
//! Core payloads are grouped by wire prefix: [`hi`], [`hk`], and [`hn`].
//! Protocol-specific additions live under [`extensions`].

use crate::wire::writer::{MessageWriter, WriteError};

mod administration;
pub mod extensions;
pub mod hi;
pub mod hk;
pub mod hn;
mod pintan;
pub(crate) mod shared;

/// Encodes and decodes the body of one segment ID and version.
pub trait SegmentPayload: ::serde::Serialize + ::serde::de::DeserializeOwned + Sized {
    /// Segment type identifier (e.g., `"HNHBK"`).
    const TYPE: &'static str;

    /// Segment version number.
    const VERSION: u16;

    /// Reads the body after [`crate::wire::ParsedSegment::decode_as`] has
    /// checked the header. Layouts with typed validation can convert the body
    /// directly to preserve static reasons that Serde's `custom` must discard.
    fn decode_body(segment: &crate::wire::ParsedSegment) -> Result<Self, crate::serde::Error> {
        crate::serde::de::from_body(segment)
    }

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
}

/// Checks layout-specific constraints in addition to the common wire grammar.
pub(crate) fn accepts_header<T: SegmentPayload>(number: u16, reference: Option<u16>) -> bool {
    let valid_number = match T::TYPE {
        "HNHBK" => number == 1,
        "HNVSK" => number == 998,
        "HNVSD" => number == 999,
        _ => true,
    };
    valid_number && T::accepts_reference(reference)
}

/// Explains why a parsed segment could not be read as the requested payload.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum DecodeError {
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
    Payload(#[source] crate::serde::Error),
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
    pub fn write_to(&self, msg: &mut MessageWriter) -> Result<(), WriteError> {
        msg.write_payload(self.seg_num, None, &self.inner)
    }
}

#[cfg(test)]
mod tests {
    use super::Segment;
    use crate::{
        segments::hk::Hksyn3,
        wire::writer::{MessageWriter, WriteError},
    };

    /// Encoding errors must not damage previously appended segments.
    #[test]
    fn serde_write_appends_only_complete_segments() {
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        Segment::new(4, Hksyn3 { mode: 1 })
            .write_to(&mut writer)
            .expect("valid request");
        assert_eq!(
            writer.write_payload(5, Some(4), &Hksyn3 { mode: 0 }),
            Err(WriteError::InvalidHeader)
        );
        assert!(matches!(
            writer.write_payload(5, None, &Hksyn3 { mode: 3 }),
            Err(WriteError::Payload(_))
        ));
        assert_eq!(bytes, b"HKSYN:4:3+1'");
    }
}
