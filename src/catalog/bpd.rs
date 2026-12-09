//! Common bank parameter fields and codecs for fixed-size parameter groups.

use super::CatalogError;
use crate::{
    field::job::JobParameters,
    wire::{ParsedSegment, writer::SegmentWriter},
};

/// Reads the mandatory prefix and exact-size, all-mandatory boolean group.
pub(super) fn decode<const N: usize>(
    s: &ParsedSegment,
) -> Result<(JobParameters, [bool; N]), CatalogError> {
    super::check_reference(s.reference(), true)?;
    if s.deg(if N == 0 { 3 } else { 4 }).is_some()
        || (N > 0 && s.deg(3).map(|d| d.0.len()) != Some(N))
    {
        return Err(CatalogError);
    }
    let prefix = JobParameters::read(s).map_err(|_| CatalogError)?;
    let mut flags = [false; N];
    for (i, flag) in flags.iter_mut().enumerate() {
        if s.is_binary(3, i) {
            return Err(CatalogError);
        }
        *flag = match s.de(3, i) {
            Some(b"J") => true,
            Some(b"N") => false,
            _ => return Err(CatalogError),
        };
    }
    Ok((prefix, flags))
}

/// Serializes the common prefix and any required parameter DEG.
pub(super) fn write(prefix: JobParameters, segment: &mut SegmentWriter<'_>, flags: &[bool]) {
    prefix.write(segment);
    if !flags.is_empty() {
        let mut deg = segment.deg();
        for &flag in flags {
            deg.de(if flag {
                b"J".as_slice()
            } else {
                b"N".as_slice()
            });
        }
    }
}

/// Defines concrete parameter payloads from verified schema tuples.
macro_rules! parameter_types {
    ($($name:ident, $id:literal, $ver:literal, {$($field:ident),*};)*) => {
        $(#[doc = concat!("Bank parameter body for `", $id, "` version ", stringify!($ver), ".")]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Common BPD prefix preceding the business-specific parameter DEG.
            pub common: JobParameters,
            $(#[doc = concat!("Parameter flag `", stringify!($field), "`.")]
            pub $field: bool,)*
        }
        impl crate::segments::SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn write(&self, s: &mut crate::wire::writer::SegmentWriter<'_>) -> Result<(), crate::wire::writer::WriteError> {
                super::bpd::write(self.common, s, &[$(self.$field),*]);
                Ok(())
            }
        }
        impl crate::segments::DecodePayload for $name {
            type Error = super::CatalogError;
            fn decode_body(s: &crate::wire::ParsedSegment) -> Result<Self, Self::Error> {
                let (common, [$($field),*]) = super::bpd::decode(s)?;
                Ok(Self { common, $($field),* })
            }
        }
        impl $name {
            /// Encodes the concrete parameter body with a checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, super::CatalogError> {
                super::encode(self, number, reference, true)
            }
        })*
    }
}
pub(super) use parameter_types;
