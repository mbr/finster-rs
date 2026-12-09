//! Binary statement responses from FinTS 3.0 Messages, C.2.1.1.1, .2 and .5.
//!
//! These codecs check the FinTS layout, not the embedded SWIFT documents.

use crate::{
    business::Error,
    segments::{DecodePayload, SegmentPayload},
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
};

/// Requires exactly one binary DE at the given top-level position.
fn document(seg: &ParsedSegment, index: usize) -> Result<&[u8], Error> {
    seg.de(index, 0)
        .filter(|_| seg.de(index, 1).is_none() && seg.is_binary(index, 0))
        .ok_or(Error::Invalid("expected binary statement"))
}

/// Rejects surplus statement documents.
fn check_count(seg: &ParsedSegment, count: usize) -> Result<(), Error> {
    if seg.deg(count).is_some() {
        return Err(Error::Invalid("unexpected statement field"));
    }
    Ok(())
}

/// Emits one framed statement without inspecting or escaping document bytes.
fn write_document(seg: &mut SegmentWriter, bytes: &[u8]) -> Result<(), WriteError> {
    if bytes.len() > MAX_BINARY_LENGTH {
        return Err(WriteError::InvalidField("statement length"));
    }
    seg.deg().de_binary(bytes);
    Ok(())
}

/// Defines a response carrying booked and optional pending transactions.
macro_rules! statements {
    ($name:ident, $id:literal, $version:literal) => {
        #[doc = concat!("Statement documents for `", $id, ":", stringify!($version), "`.")]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Booked transactions in MT 940 format.
            pub booked: Vec<u8>,
            /// Pending transactions in MT 942 format, if supplied.
            pub pending: Option<Vec<u8>>,
        }

        impl DecodePayload for $name {
            type Error = Error;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::Error> {
                super::check_reference::<Self>(seg)?;
                check_count(seg, 2)?;
                Ok(Self {
                    booked: document(seg, 0)?.to_vec(),
                    pending: match seg.deg(1) {
                        Some(g) if !g.0.is_empty() => Some(document(seg, 1)?.to_vec()),
                        _ => None,
                    },
                })
            }
        }

        impl SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $version;
            fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
                write_document(seg, &self.booked)?;
                if let Some(pending) = &self.pending {
                    write_document(seg, pending)?;
                }
                Ok(())
            }
        }
    };
}

statements!(Hikaz6, "HIKAZ", 6);
statements!(Hikaz7, "HIKAZ", 7);
statements!(Hikan6, "HIKAN", 6);
statements!(Hikan7, "HIKAN", 7);

/// Pending transactions only, in MT 942 format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hivmk1 {
    /// Bank-supplied statement bytes.
    pub pending: Vec<u8>,
}

impl DecodePayload for Hivmk1 {
    type Error = Error;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::Error> {
        super::check_reference::<Self>(seg)?;
        check_count(seg, 1)?;
        Ok(Self {
            pending: document(seg, 0)?.to_vec(),
        })
    }
}

impl SegmentPayload for Hivmk1 {
    const TYPE: &'static str = "HIVMK";
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        write_document(seg, &self.pending)
    }
}
