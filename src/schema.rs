//! Structural codecs for versioned business tables in the FinTS 3.0 GV volume.
//!
//! Use [`crate::wire::ParsedSegment::decode_as`] with a type in [`layouts`] to
//! read its named fields. For example, [`layouts::Hkipe1`] represents `HKIPE:1`.
//! These codecs check wire syntax and field shapes, not account entitlements,
//! dialog-dependent presence rules, or the contents of external documents.

pub mod codes;
mod cursor;
mod encode;
pub mod layouts;
mod scalar;
mod value_cursor;
mod value_scalar;

/// Identifies a malformed element without disclosing its contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("invalid schema body: {0}")]
pub struct Error(&'static str);

/// A date allowing all 31 day numbers in every month (FinTS `vdat`).
pub struct VirtualDate {
    /// Four-digit calendar year.
    pub year: u16,
    /// Calendar month in the range 1 through 12.
    pub month: u8,
    /// Day number in the range 1 through 31.
    pub day: u8,
}
