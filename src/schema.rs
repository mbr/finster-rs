//! Structural decoders for versioned business tables in the FinTS 3.0 GV volume.
//!
//! Use [`Body::get`] with a type in [`layouts`] to inspect named fields. These
//! decoders check wire syntax and field shapes, not account entitlements,
//! dialog-dependent presence rules, or the contents of external documents.

use std::{any::Any, fmt};

use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, WriteError},
};

pub mod codes;
mod cursor;
mod encode;
pub mod layouts;
mod scalar;

/// Owns one concrete versioned body without sizing every value for the largest layout.
pub struct Body(Box<dyn Layout>);

/// Serializes a concrete versioned business layout with a caller-supplied header.
pub trait Layout: Any + Send + Sync {
    /// Validates and appends this body to the supplied message writer.
    fn encode(
        &self,
        out: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), WriteError>;
}

impl Body {
    /// Wraps a freshly constructed version-specific record for dispatch.
    pub fn new<T: Layout>(layout: T) -> Self {
        Self(Box::new(layout))
    }

    /// Validates and serializes the segment with the supplied numbering.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, WriteError> {
        let mut bytes = Vec::new();
        self.0
            .encode(&mut MessageWriter::new(&mut bytes), number, reference)?;
        Ok(bytes)
    }

    /// Decodes an exact registered version or returns `None` for an unknown layout.
    pub fn decode(segment: &ParsedSegment) -> Result<Option<Self>, Error> {
        layouts::decode(segment)
    }

    /// Borrows the named fields when this body has the requested layout.
    pub fn get<T: Any>(&self) -> Option<&T> {
        (self.0.as_ref() as &dyn Any).downcast_ref()
    }
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SchemaBody(..)")
    }
}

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
