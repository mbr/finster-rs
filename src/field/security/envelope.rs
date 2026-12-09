//! Structural codecs for FinTS signature and encryption envelopes. These do
//! not authenticate messages, decrypt data, or negotiate security profiles.
//! Callers must validate the trailer against the active profile and message.

use std::fmt;

use sec::Secret;

use crate::{
    field::signature::UserSignature,
    segments::{
        SegmentPayload,
        hn::{Hnsha2, Hnvsd1},
    },
};

pub mod encryption;
mod field_values;
pub mod fields;
mod header_values;
mod policy;
pub mod signature;
pub(crate) mod values;

/// Signature material in an `HNSHA:2` trailer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Authentication {
    /// No authentication material in this trailer. Secoder C.2.8 carries
    /// signatures in `HKAZS` or `HIAZS`; this variant establishes neither
    /// the presence nor the validity of such a signature.
    NoInlineAuthentication,
    /// A binary HBCI validation result.
    Signature(Secret<Vec<u8>>),
    /// A PIN and optionally a TAN.
    PinTan(UserSignature),
}

impl fmt::Debug for Hnsha2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(Self::TYPE).finish_non_exhaustive()
    }
}

impl SegmentPayload for Hnsha2 {
    const TYPE: &'static str = "HNSHA";
    const VERSION: u16 = 2;
}

impl SegmentPayload for Hnvsd1 {
    const TYPE: &'static str = "HNVSD";
    const VERSION: u16 = 1;
}
