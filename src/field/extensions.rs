//! FinTS 3.0 verification-of-payee and push-registration fields and codecs.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] to read a concrete payload and
//! [`crate::wire::writer::MessageWriter::write_payload`] to encode it.
//!
//! The 4.1 *Messages - Finanzdatenformate* volume (sections A-C) describes
//! embedded DTAUS, DTAZV and SWIFT MT records, not additional 3.0 segments.

use jiff::civil::{Date, Time};

pub(crate) mod binary;
mod expiry;
pub(crate) mod fields;
use binary::{Binary, BinaryRef};
use fields::{Bounded, Bpd, OptionalText, PageSize};

/// Declares extension layouts, which accept headers with or without a reference.
macro_rules! extension_payload {
    ($name:path, $id:literal) => {
        impl $crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 1;

            fn accepts_reference(_: Option<u16>) -> bool {
                true
            }
        }
    };
}

extension_payload!(crate::segments::hk::Hkpur1, "HKPUR");
extension_payload!(crate::segments::hi::Hipur1, "HIPUR");
extension_payload!(crate::segments::hk::Hkpua1, "HKPUA");
extension_payload!(crate::segments::hi::Hipua1, "HIPUA");
extension_payload!(crate::segments::hk::Hkprb1, "HKPRB");
extension_payload!(crate::segments::hi::Hiprb1, "HIPRB");
extension_payload!(crate::segments::hk::Hkprl1, "HKPRL");
extension_payload!(crate::segments::hi::Hipurs1, "HIPURS");
extension_payload!(crate::segments::hi::Hiprbs1, "HIPRBS");
extension_payload!(crate::segments::hk::Hkvpp1, "HKVPP");
extension_payload!(crate::segments::hk::Hkvpa1, "HKVPA");
extension_payload!(crate::segments::hk::Hkvoo1, "HKVOO");
extension_payload!(crate::segments::hi::Hivoo1, "HIVOO");
extension_payload!(crate::segments::hi::Hivpps1, "HIVPPS");
extension_payload!(crate::segments::hi::Hivpas1, "HIVPAS");
extension_payload!(crate::segments::hi::Hivoos1, "HIVOOS");
extension_payload!(crate::segments::hi::Hivpp1, "HIVPP");
extension_payload!(crate::segments::hi::Hipuas1, "HIPUAS");
extension_payload!(crate::segments::hi::Hiprls1, "HIPRLS");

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
