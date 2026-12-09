//! Typed FinTS 3.0 security segment codecs.
//!
//! Use [`ParsedSegment::decode_as`] to request a concrete payload such as
//! [`pins::Hipins1`], which represents `HIPINS:1` for reading and writing.
//! Use [`crate::parse_message`] for wire input: a body containing binary
//! data cannot be validated after its binary framing information is lost.
//!
//! The codecs describe message fields, not whether a bank authorized a TAN
//! method, accepted an order, or produced a valid signature. In particular,
//! decoded envelope algorithm codes are not a list of supported algorithms.
//! Binary signatures, certificates and encrypted content remain opaque.
//!
//! The mobile deletion parameter identifier is `HITMLS` in the PIN/TAN format
//! tables (C.3.4.4.1 and E.2.3.4.1). The transposed spelling `HIMTLS` in the
//! F.1 index is not accepted as a wire alias.

use crate::{
    field::job::JobParameters,
    wire::{
        ParsedSegment,
        writer::{WireText, WriteError},
    },
};

pub mod envelope;
pub mod hbci;
pub mod legacy_mobile;
pub mod legacy_params;
pub mod legacy_tan;
pub mod media;
pub mod mobile;
pub mod params;
pub mod pins;
pub mod pintan;
pub mod secoder;
pub mod tan;

/// Describes a schema failure without recording payload bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum SecurityError {
    /// A required field, group or code violates its schema.
    #[error("invalid security segment field: {0}")]
    Field(&'static str),
    /// A value cannot be emitted by the wire writer.
    #[error("invalid security segment encoding")]
    Write(#[from] WriteError),
}

impl From<SecurityError> for WriteError {
    fn from(error: SecurityError) -> Self {
        match error {
            SecurityError::Field(name) => Self::InvalidField(name),
            SecurityError::Write(source) => source,
        }
    }
}

/// Reads a BPD job prefix without interpreting the advertised security class.
fn read_job(s: &ParsedSegment) -> Result<JobParameters, SecurityError> {
    JobParameters::read(s).map_err(|_| SecurityError::Field("job parameters"))
}

/// Checks body cardinality, without traversing already parsed groups.
fn groups(s: &ParsedSegment, min: usize, max: usize) -> Result<(), SecurityError> {
    if (min != 0 && s.deg(min - 1).is_none()) || s.deg(max).is_some() {
        return Err(SecurityError::Field("group count"));
    }
    Ok(())
}

/// Checks element cardinality in a required group.
fn shape(s: &ParsedSegment, g: usize, min: usize, max: usize) -> Result<(), SecurityError> {
    if s.deg(g)
        .is_some_and(|group| (min..=max).contains(&group.0.len()))
    {
        Ok(())
    } else {
        Err(SecurityError::Field("element count"))
    }
}

/// Decodes a required Latin-1 alphanumeric field.
fn text(s: &ParsedSegment, g: usize, d: usize, max: usize) -> Result<String, SecurityError> {
    let b = s
        .de(g, d)
        .filter(|b| (1..=max).contains(&b.len()) && !s.is_binary(g, d))
        .ok_or(SecurityError::Field("text"))?;
    let value: String = b.iter().copied().map(char::from).collect();
    if value.trim_matches(' ') != value || WireText::an(&value).is_err() {
        return Err(SecurityError::Field("text"));
    }
    Ok(value)
}

/// Reads a nonempty binary field, requiring original binary framing.
fn binary(s: &ParsedSegment, g: usize, d: usize, max: usize) -> Result<&[u8], SecurityError> {
    s.de(g, d)
        .filter(|b| (1..=max).contains(&b.len()) && s.is_binary(g, d))
        .ok_or(SecurityError::Field("binary"))
}

/// Decodes a canonical, bounded, unsigned `num` element.
fn number(s: &ParsedSegment, g: usize, d: usize, max: usize) -> Result<u32, SecurityError> {
    let b = s
        .de(g, d)
        .filter(|b| {
            (1..=max).contains(&b.len()) && !s.is_binary(g, d) && !(b.len() > 1 && b[0] == b'0')
        })
        .ok_or(SecurityError::Field("number"))?;
    b.iter()
        .try_fold(0u32, |n, &c| {
            n.checked_mul(10)?
                .checked_add(u32::from(c.checked_sub(b'0').filter(|v| *v <= 9)?))
        })
        .ok_or(SecurityError::Field("number"))
}
