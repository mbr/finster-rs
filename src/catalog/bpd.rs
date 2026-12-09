//! Common bank parameter fields and codecs for fixed-size parameter groups.

use super::CatalogError;
use crate::{
    field::job::JobParameters,
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Reads the mandatory prefix and exact-size, all-mandatory boolean group.
pub(super) fn decode<const N: usize>(
    s: &ParsedSegment,
) -> Result<(JobParameters, [bool; N]), CatalogError> {
    super::required_reference(s.reference())?;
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
pub(super) fn encode(
    prefix: JobParameters,
    id: &str,
    version: u16,
    number: u16,
    reference: Option<u16>,
    flags: &[bool],
) -> Result<Vec<u8>, CatalogError> {
    let reference = super::required_reference(reference)?;
    let mut out = Vec::new();
    let mut writer = MessageWriter::new(&mut out);
    let mut segment = writer
        .segment_with_reference(id, number, version, reference)
        .map_err(|_| CatalogError)?;
    prefix.write(&mut segment);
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
    drop(segment);
    Ok(out)
}

/// Defines named bodies and exact dispatch arms from verified schema tuples.
macro_rules! parameter_types {
    ($($name:ident, $id:literal, $ver:literal, {$($field:ident),*};)*) => {
        $(#[doc = concat!("Bank parameter body for `", $id, "` version ", stringify!($ver), ".")]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Common BPD prefix preceding the business-specific parameter DEG.
            pub common: JobParameters,
            $(#[doc = concat!("Parameter flag `", stringify!($field), "`.")]
            pub $field: bool,)*
        })*

        /// A versioned bank parameter body with its concrete field layout.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Parameters {
            $(#[doc = concat!("Carries `", $id, "` version ", stringify!($ver), ".")]
            $name($name),)*
        }

        /// Exact identifier/version pairs implemented by the generated codecs.
        pub const LAYOUTS: &[(&str, u16)] = &[$(($id, $ver),)*];

        impl Parameters {
            /// Decodes a recognized parameter body, rejecting any extra field.
            pub fn decode(s: &crate::wire::ParsedSegment) -> Result<Option<Self>, super::CatalogError> {
                match (s.seg_type(), s.version()) {
                    $(($id, $ver) => {
                        let (common, [$($field),*]) = super::bpd::decode(s)?;
                        Ok(Some(Self::$name($name {common, $($field),*})))
                    })*
                    _ => Ok(None),
                }
            }

            /// Encodes the concrete parameter body with a checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, super::CatalogError> {
                match self {
                    $(Self::$name(p) => super::bpd::encode(p.common, $id, $ver, number, reference, &[$(p.$field),*]),)*
                }
            }
        }
    }
}
pub(super) use parameter_types;
