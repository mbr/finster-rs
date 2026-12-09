//! PIN management, TAN generator registration, synchronization and usage.
//!
//! These codecs check individual segments, not dialog state, signatures, or
//! bank-specific restrictions on PINs and TANs. Requests omit the segment
//! reference; parameters reference `HKVVB` and `HITAZ` references `HKTAZ`.
//! Matching the reference to the actual request requires dialog context.

use sec::Secret;

use super::{SecurityError, groups, read_job, shape, text};
use crate::{
    field::job::JobParameters,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WireText, WriteError},
    },
};

pub mod account;
pub mod generator;
pub mod sync;
pub mod usage;

/// Identifies the operation described by a PIN management parameter segment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PinOperation {
    /// Replace the PIN.
    Change,
    /// Block online access.
    Lock,
    /// Clear a PIN block.
    Unlock,
}

/// Contains the body of a PIN or TAN administration segment.
pub enum Payload {
    /// Carries the replacement PIN, if supplied (`HKPAE`).
    ChangePin(Option<Secret<String>>),
    /// Requests a PIN block (`HKPSP`).
    LockPin,
    /// Requests removal of a PIN block (`HKPSA`).
    UnlockPin,
    /// Advertises limits for a PIN management order.
    PinParameters(PinOperation, JobParameters),
    /// Registers or changes a TAN medium.
    Registration(generator::Payload),
    /// Synchronizes the generator counter.
    Synchronization(sync::Payload),
    /// Requests or reports TAN list usage.
    Usage(usage::Payload),
}

/// Decodes the segment body according to its identifier and version.
pub fn decode(s: &ParsedSegment) -> Result<Payload, SecurityError> {
    match (s.seg_type(), s.version()) {
        ("HKPAE", 1) => {
            check_reference(s.seg_type(), s.reference())?;
            groups(s, 0, 1)?;
            if s.deg(0).is_some() {
                shape(s, 0, 0, 1)?;
            }
            Ok(Payload::ChangePin(optional(s, 0, 0, 99)?.map(Secret::new)))
        }
        ("HKPSP" | "HKPSA", 1) => {
            check_reference(s.seg_type(), s.reference())?;
            groups(s, 0, 0)?;
            Ok(if s.seg_type() == "HKPSP" {
                Payload::LockPin
            } else {
                Payload::UnlockPin
            })
        }
        ("HIPAES" | "HIPSPS" | "HIPSAS", 1) => {
            check_reference(s.seg_type(), s.reference())?;
            groups(s, 3, 3)?;
            let op = match s.seg_type() {
                "HIPAES" => PinOperation::Change,
                "HIPSPS" => PinOperation::Lock,
                _ => PinOperation::Unlock,
            };
            Ok(Payload::PinParameters(op, read_job(s)?))
        }
        ("HKTAU" | "HITAUS", _) => generator::decode(s).map(Payload::Registration),
        ("HKTSY" | "HITSYS", _) => sync::decode(s).map(Payload::Synchronization),
        ("HKTAZ" | "HITAZ" | "HITAZS", _) => usage::decode(s).map(Payload::Usage),
        _ => Err(SecurityError::Unsupported),
    }
}

/// Checks a secret before writing it, without silently stripping spaces.
fn wire_secret<'a>(
    value: &'a Secret<String>,
    max: usize,
    field: &'static str,
) -> Result<WireText<'a>, WriteError> {
    let value = value.reveal();
    if value.trim_matches(' ') != value {
        return Err(WriteError::InvalidField(field));
    }
    WireText::an_required(value, max, field)
}

/// Reads optional text without mistaking an empty binary element for omission.
fn optional(
    s: &ParsedSegment,
    g: usize,
    d: usize,
    max: usize,
) -> Result<Option<String>, SecurityError> {
    if !s.is_binary(g, d) && s.de(g, d).is_none_or(<[u8]>::is_empty) {
        Ok(None)
    } else {
        text(s, g, d, max).map(Some)
    }
}

/// Checks reference presence for a recognized PIN/TAN administration segment.
fn check_reference(kind: &str, reference: Option<u16>) -> Result<(), SecurityError> {
    if kind.starts_with("HI") != reference.is_some() {
        return Err(SecurityError::Field("segment reference"));
    }
    Ok(())
}

/// Appends a body and its supplied header as a single writer operation.
fn append(
    msg: &mut MessageWriter<'_>,
    kind: &str,
    n: u16,
    v: u16,
    reference: Option<u16>,
    body: impl FnOnce(&mut SegmentWriter<'_>) -> Result<(), WriteError>,
) -> Result<(), SecurityError> {
    check_reference(kind, reference)?;
    msg.append_with_reference(kind, n, v, reference, body)?;
    Ok(())
}

impl Payload {
    /// Appends the payload with a segment number and optional segment reference.
    pub fn write_to(
        &self,
        n: u16,
        reference: Option<u16>,
        msg: &mut MessageWriter<'_>,
    ) -> Result<(), SecurityError> {
        match self {
            Self::ChangePin(pin) => append(msg, "HKPAE", n, 1, reference, |seg| {
                if let Some(pin) = pin {
                    seg.deg().de(wire_secret(pin, 99, "PIN")?);
                }
                Ok(())
            }),
            Self::LockPin => append(msg, "HKPSP", n, 1, reference, |_| Ok(())),
            Self::UnlockPin => append(msg, "HKPSA", n, 1, reference, |_| Ok(())),
            Self::PinParameters(op, params) => {
                let kind = match op {
                    PinOperation::Change => "HIPAES",
                    PinOperation::Lock => "HIPSPS",
                    PinOperation::Unlock => "HIPSAS",
                };
                append(msg, kind, n, 1, reference, |seg| {
                    params.write(seg);
                    Ok(())
                })
            }
            Self::Registration(value) => value.write_to(n, reference, msg),
            Self::Synchronization(value) => value.write_to(n, reference, msg),
            Self::Usage(value) => value.write_to(n, reference, msg),
        }
    }
}
