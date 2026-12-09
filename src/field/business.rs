//! Fields and codec helpers for FinTS business operations.
//!
//! Segment-level validation does not replace negotiation against bank and
//! customer parameters or checks that need the enclosing dialog.

pub mod baz;
pub(crate) mod binary;
pub mod eue;
pub mod frd;
pub(crate) mod institution;
pub mod kif;
pub mod pks;
pub mod sal;
pub mod settings;
pub mod transactions;

use thiserror::Error;

use crate::{
    segments::SegmentPayload,
    wire::writer::{MessageWriter, WriteError},
};

/// Encodes a concrete business segment, checking its number and reference.
pub fn encode<T: SegmentPayload>(
    body: &T,
    number: u16,
    reference: Option<u16>,
) -> Result<Vec<u8>, WriteError> {
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes).write_payload(number, reference, body)?;
    Ok(bytes)
}

/// Describes a failure to apply a business segment layout.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum Error {
    /// The segment violates the selected layout.
    #[error("invalid business segment: {0}")]
    Invalid(&'static str),
    /// A shared FinTS field is malformed.
    #[error(transparent)]
    Field(#[from] crate::field::Error),
}
