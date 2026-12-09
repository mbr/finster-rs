//! Shared reader information layouts (PIN/TAN C.3.1.2 and Secoder D.1).

use sec::Secret;

use super::{Hihsi1, Hihsis1, Hkhsi1, reference};
use crate::{
    security::{SecurityError, groups, read_job, shape, text},
    segments::{DecodePayload, SegmentPayload},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Tests for a present scalar, rejecting composites rather than ignoring them.
fn present(s: &ParsedSegment, g: usize) -> Result<bool, SecurityError> {
    if s.deg(g).is_none() {
        return Ok(false);
    }
    shape(s, g, 0, 1)?;
    Ok(s.de(g, 0).is_some())
}

/// Reads an optional scalar text field.
fn optional(
    s: &ParsedSegment,
    g: usize,
    max: usize,
) -> Result<Option<Secret<String>>, SecurityError> {
    present(s, g)?
        .then(|| text(s, g, 0, max).map(Secret::new))
        .transpose()
}

/// Reads a mandatory FinTS yes/no code.
fn flag(s: &ParsedSegment, g: usize, d: usize) -> Result<bool, SecurityError> {
    match text(s, g, d, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("reader flag")),
    }
}

/// Encodes a yes/no code.
fn code(v: bool) -> &'static [u8] {
    if v { b"J" } else { b"N" }
}

/// Writes optional scalar groups, dropping only trailing omissions.
fn fields(s: &mut SegmentWriter<'_>, values: &[Option<WireText<'_>>]) {
    if let Some(last) = values.iter().rposition(Option::is_some) {
        for value in &values[..=last] {
            let mut group = s.deg();
            if let Some(value) = value {
                group.de(value);
            }
        }
    }
}

/// Validates a present field before emitting it.
fn field(value: &Option<Secret<String>>, max: usize) -> Result<Option<WireText<'_>>, WriteError> {
    value
        .as_ref()
        .map(|s| WireText::an_required(s.reveal(), max, "reader information"))
        .transpose()
}

impl DecodePayload for Hkhsi1 {
    type Error = SecurityError;
    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, false)?;
        groups(s, 1, 3)?;
        shape(s, 0, 1, 1)?;
        let confirmation = present(s, 2)?.then(|| flag(s, 2, 0)).transpose()?;
        match text(s, 0, 0, 1)?.as_str() {
            "G" => Ok(Self::Generator {
                reader_id: optional(s, 1, 30)?,
                confirmation,
            }),
            "S" if !present(s, 1)? => Ok(Self::Secoder { confirmation }),
            "S" => Err(SecurityError::Field("Secoder reader ID")),
            _ => Err(SecurityError::Field("reader class")),
        }
    }
}

impl SegmentPayload for Hkhsi1 {
    const TYPE: &'static str = "HKHSI";
    const VERSION: u16 = 1;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        let (class, id, confirmation) = match self {
            Self::Generator {
                reader_id,
                confirmation,
            } => (b"G", field(reader_id, 30)?, confirmation),
            Self::Secoder { confirmation } => (b"S", None, confirmation),
        };
        s.deg().de(class.as_slice());
        if id.is_some() || confirmation.is_some() {
            let mut group = s.deg();
            if let Some(id) = id {
                group.de(id);
            }
        }
        if let Some(v) = confirmation {
            s.deg().de(code(*v));
        }
        Ok(())
    }
}

impl DecodePayload for Hihsi1 {
    type Error = SecurityError;
    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, true)?;
        groups(s, 0, 5)?;
        Ok(Self {
            reader_id: optional(s, 0, 30)?,
            manufacturer: optional(s, 1, 64)?,
            device_class: optional(s, 2, 64)?,
            model: optional(s, 3, 64)?,
            firmware: optional(s, 4, 64)?,
        })
    }
}

impl SegmentPayload for Hihsi1 {
    const TYPE: &'static str = "HIHSI";
    const VERSION: u16 = 1;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        fields(
            s,
            &[
                field(&self.reader_id, 30)?,
                field(&self.manufacturer, 64)?,
                field(&self.device_class, 64)?,
                field(&self.model, 64)?,
                field(&self.firmware, 64)?,
            ],
        );
        Ok(())
    }
}

impl DecodePayload for Hihsis1 {
    type Error = SecurityError;
    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, true)?;
        groups(s, 4, 4)?;
        shape(s, 3, 2, 2)?;
        Ok(Self {
            header: read_job(s)?,
            reader_id_required: flag(s, 3, 0)?,
            confirmation_required: flag(s, 3, 1)?,
        })
    }
}

impl SegmentPayload for Hihsis1 {
    const TYPE: &'static str = "HIHSIS";
    const VERSION: u16 = 1;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.header.write(s);
        s.deg()
            .de(code(self.reader_id_required))
            .de(code(self.confirmation_required));
        Ok(())
    }
}
