//! Common bank parameter fields and codecs for fixed-size parameter groups.

use super::CatalogError;
use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, SegmentWriter},
};

/// Describes the order and signature limits advertised for one business type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommonParameters {
    /// Maximum number of orders per customer message (`num ..3`).
    pub max_orders: u16,
    /// Minimum number of signatures (`0..=3`).
    pub min_signatures: u8,
    /// Required security class (`0..=4`).
    pub security_class: u8,
}

/// Reads one canonically encoded numeric scalar occupying an entire DEG.
fn number(s: &ParsedSegment, i: usize, width: usize) -> Result<u16, CatalogError> {
    let data = s.de(i, 0).ok_or(CatalogError)?;
    if s.de(i, 1).is_some()
        || s.is_binary(i, 0)
        || data.is_empty()
        || data.len() > width
        || (data.len() > 1 && data[0] == b'0')
    {
        return Err(CatalogError);
    }
    data.iter().try_fold(0, |v, b| {
        b.is_ascii_digit()
            .then(|| v * 10 + u16::from(b - b'0'))
            .ok_or(CatalogError)
    })
}

impl CommonParameters {
    /// Enforces the restricted signature count and security code domains.
    fn validate(self) -> Result<Self, CatalogError> {
        (self.max_orders <= 999 && self.min_signatures <= 3 && self.security_class <= 4)
            .then_some(self)
            .ok_or(CatalogError)
    }

    /// Reads the three scalar limits preceding any business-specific DEG.
    pub(super) fn decode_prefix(s: &ParsedSegment) -> Result<Self, CatalogError> {
        Self {
            max_orders: number(s, 0, 3)?,
            min_signatures: number(s, 1, 1)? as u8,
            security_class: number(s, 2, 1)? as u8,
        }
        .validate()
    }

    /// Writes the checked scalar limits to independent DEGs.
    pub(super) fn write_prefix(self, s: &mut SegmentWriter<'_>) -> Result<(), CatalogError> {
        self.validate()?;
        s.deg().de(self.max_orders);
        s.deg().de(u16::from(self.min_signatures));
        s.deg().de(u16::from(self.security_class));
        Ok(())
    }

    /// Reads the mandatory prefix and exact-size, all-mandatory boolean group.
    pub(super) fn decode<const N: usize>(
        s: &ParsedSegment,
    ) -> Result<(Self, [bool; N]), CatalogError> {
        super::required_reference(s.reference())?;
        if s.deg(if N == 0 { 3 } else { 4 }).is_some()
            || (N > 0 && s.deg(3).map(|d| d.0.len()) != Some(N))
        {
            return Err(CatalogError);
        }
        let prefix = Self::decode_prefix(s)?;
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
        self,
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
        self.write_prefix(&mut segment)?;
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
}

/// Defines named bodies and exact dispatch arms from verified schema tuples.
macro_rules! parameter_types {
    ($($name:ident, $id:literal, $ver:literal, {$($field:ident),*};)*) => {
        $(#[doc = concat!("Bank parameter body for `", $id, "` version ", stringify!($ver), ".")]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Common BPD prefix preceding the business-specific parameter DEG.
            pub common: CommonParameters,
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
                        let (common, [$($field),*]) = CommonParameters::decode(s)?;
                        Ok(Some(Self::$name($name {common, $($field),*})))
                    })*
                    _ => Ok(None),
                }
            }

            /// Encodes the concrete parameter body with a checked common header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, super::CatalogError> {
                match self {
                    $(Self::$name(p) => p.common.encode($id, $ver, number, reference, &[$(p.$field),*]),)*
                }
            }
        }
    }
}
pub(super) use parameter_types;
