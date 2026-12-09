//! Typed codecs for FinTS business operations.
//!
//! Use [`crate::parse_message`] for received bytes: constructing a
//! [`ParsedSegment`] from raw groups discards binary framing information.
//! Segment-level validation does not replace negotiation against bank and
//! customer parameters or checks that need the enclosing dialog.

pub mod baz;
pub mod binary;
pub mod eue;
pub mod frd;
mod institution;
pub mod kif;
pub mod pks;
pub mod sal;
pub mod settings;
pub mod transactions;

use thiserror::Error;

use crate::{
    segments::{DecodePayload, SegmentPayload},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Encodes a concrete business segment, checking its number and reference.
pub fn encode<T: DecodePayload<Error = Error>>(
    body: &T,
    number: u16,
    reference: Option<u16>,
) -> Result<Vec<u8>, WriteError> {
    check_header(T::TYPE, number, reference).map_err(|_| WriteError::InvalidHeader)?;
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes).append_with_reference(
        T::TYPE,
        number,
        T::VERSION,
        reference,
        |seg| body.write(seg),
    )?;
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

/// Checks the business header after the caller has selected the layout.
fn check_reference<T: SegmentPayload>(seg: &ParsedSegment) -> Result<(), Error> {
    check_header(T::TYPE, seg.seg_num(), seg.reference())
}

/// Checks numbering and reference presence. Correlating a bank response
/// with a particular customer request requires the enclosing dialog.
fn check_header(id: &str, number: u16, reference: Option<u16>) -> Result<(), Error> {
    if !(1..=999).contains(&number) || reference.is_some_and(|n| !(1..=999).contains(&n)) {
        return Err(Error::Invalid("segment number or reference out of range"));
    }
    if reference.is_some() != id.starts_with("HI") {
        return Err(Error::Invalid("incorrect segment reference presence"));
    }
    Ok(())
}

/// Rejects binary framing in a layout consisting entirely of text DEs.
fn reject_binary(seg: &ParsedSegment) -> Result<(), Error> {
    let mut i = 0;
    while let Some(group) = seg.deg(i) {
        if (0..group.0.len()).any(|j| seg.is_binary(i, j)) {
            return Err(Error::Invalid("unexpected binary data element"));
        }
        i += 1;
    }
    Ok(())
}
