//! Typed FinTS 3.0 security segment codecs.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] to request a concrete payload
//! such as [`pins::Hipins1`], which represents `HIPINS:1` for reading and writing.
//! Use [`crate::parse_message`] for wire input: a body containing binary
//! data cannot be validated after its binary framing information is lost.
//!
//! The codecs describe message fields, not whether a bank authorized a TAN
//! method, accepted an order, or produced a valid signature. In particular,
//! decoded envelope algorithm codes are not a list of supported algorithms.
//! Binary signatures, certificates and encrypted content remain opaque.
//!
//! The mobile deletion parameter identifier is `HITMLS` in the PIN/TAN format
//! tables (C.3.4.4.1 and E.2.3.4.1). The transposed spelling `HIMTLS` in the
//! F.1 index is not accepted as a wire alias.

use crate::wire::writer::WriteError;

pub mod envelope;
pub mod hbci;
pub mod legacy_mobile;
pub mod legacy_params;
pub mod legacy_tan;
pub mod media;
pub mod mobile;
pub mod params;
pub mod pins;
pub mod pintan;
pub mod secoder;
pub mod tan;

/// Describes a schema failure without recording payload bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum SecurityError {
    /// A required field, group or code violates its schema.
    #[error("invalid security segment field: {0}")]
    Field(&'static str),
    /// A value cannot be emitted by the wire writer.
    #[error("invalid security segment encoding")]
    Write(#[from] WriteError),
}

impl From<SecurityError> for WriteError {
    fn from(error: SecurityError) -> Self {
        match error {
            SecurityError::Field(name) => Self::InvalidField(name),
            SecurityError::Write(source) => source,
        }
    }
}
