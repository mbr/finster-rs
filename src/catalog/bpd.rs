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

/// Defines the body with three scalar DEGs and, when declared, one flag DEG.
macro_rules! parameter_struct {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common BPD prefix.
            pub common: JobParameters,
        }
    };
    ($(#[$doc:meta])* $name:ident $(, $field:ident)+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Common BPD prefix preceding the business-specific parameter DEG.
            pub common: JobParameters,
            $(#[doc = concat!("Parameter flag `", stringify!($field), "`.")]
            pub $field: bool,)+
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let (max, signatures, class) = self.common.into();
                (max, signatures, class, ($(self.$field,)+))
                    .serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (max, signatures, class, ($($field,)+)) =
                    ::serde::Deserialize::deserialize(deserializer)?;
                let common = JobParameters::new(max, signatures, class)
                    .map_err(::serde::de::Error::custom)?;
                Ok(Self { common, $($field,)+ })
            }
        }
    };
}
pub(super) use parameter_struct;

/// Defines concrete parameter payloads from verified schema tuples.
macro_rules! parameter_types {
    ($($name:ident, $id:literal, $ver:literal, {$($field:ident),*};)*) => {
        $(super::bpd::parameter_struct!(
            #[doc = concat!("Bank parameter body for `", $id, "` version ", stringify!($ver), ".")]
            $name $(, $field)*
        );
        impl crate::segments::SegmentPayload for $name {
            type DecodeError = super::CatalogError;
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn accepts_reference(reference: Option<u16>) -> bool { reference.is_some() }
            fn write(&self, s: &mut crate::wire::writer::SegmentWriter<'_>) -> Result<(), crate::wire::writer::WriteError> {
                super::bpd::write(self.common, s, &[$(self.$field),*]);
                Ok(())
            }
            fn decode_body(s: &crate::wire::ParsedSegment) -> Result<Self, Self::DecodeError> {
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
