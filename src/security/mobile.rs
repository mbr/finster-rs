//! Encodes and decodes `Security_PINTAN` C.3.4 mobile management segments.

use super::{SecurityError, text};
use crate::wire::{ParsedSegment, writer::MessageWriter};

pub mod order;
pub mod parameters;

/// One management order or bank parameter segment.
#[derive(Debug)]
pub enum Mobile {
    /// A customer order to manage a medium.
    Order(order::Order),
    /// Bank parameters governing the corresponding order.
    Parameters(parameters::Parameters),
}

/// Decodes the segment without interpreting dialog or bank state.
pub fn decode(s: &ParsedSegment) -> Result<Mobile, SecurityError> {
    if s.seg_type().starts_with("HK") {
        order::Order::decode(s).map(Mobile::Order)
    } else {
        parameters::Parameters::decode(s).map(Mobile::Parameters)
    }
}

impl Mobile {
    /// Writes a segment with the supplied message-local segment number.
    pub fn write(&self, out: &mut MessageWriter<'_>, number: u16) -> Result<(), SecurityError> {
        match self {
            Self::Order(o) => o.write(out, number),
            Self::Parameters(p) => p.write(out, number),
        }
    }
}

/// Converts a FinTS boolean to its wire value.
fn yes_no(b: bool) -> &'static [u8] {
    if b { b"J" } else { b"N" }
}

/// Reads a required FinTS boolean.
fn flag(s: &ParsedSegment, g: usize, d: usize) -> Result<bool, SecurityError> {
    match text(s, g, d, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("boolean")),
    }
}
