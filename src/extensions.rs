//! FinTS 3.0 verification-of-payee and push-registration segment bodies.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] to read a concrete payload and
//! [`crate::wire::writer::MessageWriter::write_payload`] to encode it.
//!
//! The 4.1 *Messages - Finanzdatenformate* volume (sections A-C) describes
//! embedded DTAUS, DTAZV and SWIFT MT records, not additional 3.0 segments.

use jiff::civil::{Date, Time};

mod binary;
mod expiry;
mod fields;
use binary::{Binary, BinaryRef};
use fields::{Bounded, Bpd, OptionalText, PageSize};

/// Declares extension layouts, which accept headers with or without a reference.
macro_rules! extension_payload {
    ($name:ident, $id:literal) => {
        impl $crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 1;

            fn accepts_reference(_: Option<u16>) -> bool {
                true
            }
        }
    };
}

pub mod push;
pub mod vop;

/// A bank-local validity deadline in FinTS `tsp` format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Expiry {
    /// Date on which the identifier expires.
    pub date: Date,
    /// Local time when the bank provides a more precise deadline.
    pub time: Option<Time>,
}
