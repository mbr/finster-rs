//! Version-specific codecs for FinTS administrative segment bodies.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] to read a concrete response.
//! These codecs operate on individual segments, not whole-dialog sequencing rules.
//! Feedback parameters and account-extension text are retained without interpreting
//! code-specific bank instructions or embedded JSON.

pub mod envelope;
pub mod feedback;
pub mod misc;
pub mod parameters;
pub mod profiles;
pub mod status;

use crate::{
    segments::SegmentPayload,
    wire::writer::{MessageWriter, WriteError},
};

/// Administrative payload numbered by its caller with a fixed reference policy.
pub trait NumberedPayload: SegmentPayload {
    /// Writes a complete segment atomically after checking its reference.
    fn encode(
        &self,
        writer: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), WriteError> {
        writer.write_payload(number, reference, self)
    }
}
