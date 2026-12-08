//! Shared reader information layouts (PIN/TAN C.3.1.2 and Secoder D.1).

use sec::Secret;

use crate::{
    security::{ParameterHeader, SecurityError, groups, shape, text},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WireText},
    },
};

/// Carries reader information or the bank's requirements for reporting it.
#[derive(Debug)]
pub enum Reader {
    /// Reports an HHD. The bank parameters determine which fields are required.
    Generator {
        /// Identifies the reader to the bank.
        reader_id: Option<Secret<String>>,
        /// Records the customer's explicit procedure confirmation.
        confirmation: Option<bool>,
    },
    /// Reports a Secoder without disclosing its shared secret reader ID.
    Secoder {
        /// Records the customer's explicit procedure confirmation.
        confirmation: Option<bool>,
    },
    /// Describes the reader identified by the referenced request.
    Response {
        /// Identifies an HHD; must be absent for a Secoder request.
        reader_id: Option<Secret<String>>,
        /// Names the device manufacturer.
        manufacturer: Option<Secret<String>>,
        /// Classifies the device.
        device_class: Option<Secret<String>>,
        /// Names the device model.
        model: Option<Secret<String>>,
        /// Identifies the firmware version.
        firmware: Option<Secret<String>>,
    },
    /// Specifies the bank's reader reporting requirements.
    Parameters {
        /// Specifies common order limits.
        header: ParameterHeader,
        /// Requires an ID for an HHD request.
        reader_id_required: bool,
        /// Requires the confirmation field in a request.
        confirmation_required: bool,
    },
}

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

/// Borrows an attribute explicitly for writing or inspection.
fn attribute(value: &Option<Secret<String>>) -> Option<&str> {
    value.as_ref().map(|s| s.reveal().as_str())
}

/// Reads a mandatory FinTS yes/no code.
fn flag(s: &ParsedSegment, g: usize, d: usize) -> Result<bool, SecurityError> {
    match text(s, g, d, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("reader flag")),
    }
}

/// Decodes a reader segment. Checking BPD requirements or matching a response
/// ID to the request class additionally requires dialog context.
pub fn decode(s: &ParsedSegment) -> Result<Reader, SecurityError> {
    if s.version() != 1 {
        return Err(SecurityError::Unsupported);
    }
    match s.seg_type() {
        "HKHSI" => {
            if s.reference().is_some() {
                return Err(SecurityError::Field("segment reference"));
            }
            groups(s, 1, 3)?;
            shape(s, 0, 1, 1)?;
            let confirmation = present(s, 2)?.then(|| flag(s, 2, 0)).transpose()?;
            match text(s, 0, 0, 1)?.as_str() {
                "G" => Ok(Reader::Generator {
                    reader_id: optional(s, 1, 30)?,
                    confirmation,
                }),
                "S" if !present(s, 1)? => Ok(Reader::Secoder { confirmation }),
                "S" => Err(SecurityError::Field("Secoder reader ID")),
                _ => Err(SecurityError::Field("reader class")),
            }
        }
        "HIHSI" => {
            if s.reference().is_none() {
                return Err(SecurityError::Field("segment reference"));
            }
            groups(s, 0, 5)?;
            Ok(Reader::Response {
                reader_id: optional(s, 0, 30)?,
                manufacturer: optional(s, 1, 64)?,
                device_class: optional(s, 2, 64)?,
                model: optional(s, 3, 64)?,
                firmware: optional(s, 4, 64)?,
            })
        }
        "HIHSIS" => {
            if s.reference().is_none() {
                return Err(SecurityError::Field("segment reference"));
            }
            groups(s, 4, 4)?;
            shape(s, 3, 2, 2)?;
            Ok(Reader::Parameters {
                header: ParameterHeader::decode(s)?,
                reader_id_required: flag(s, 3, 0)?,
                confirmation_required: flag(s, 3, 1)?,
            })
        }
        _ => Err(SecurityError::Unsupported),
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

/// Validates a present field before opening the segment.
fn field(value: Option<&str>, max: usize) -> Result<Option<WireText<'_>>, SecurityError> {
    Ok(value
        .map(|s| WireText::an_required(s, max, "reader information"))
        .transpose()?)
}

impl Reader {
    /// Writes a version-one segment with the supplied sequence and reference.
    pub fn write(
        &self,
        w: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), SecurityError> {
        match self {
            Self::Generator { confirmation, .. } | Self::Secoder { confirmation } => {
                if reference.is_some() {
                    return Err(SecurityError::Field("segment reference"));
                }
                let (class, id) = match self {
                    Self::Generator { reader_id, .. } => {
                        (b"G", reader_id.as_ref().map(|id| id.reveal().as_str()))
                    }
                    _ => (b"S", None),
                };
                let id = field(id, 30)?;
                let mut s = w.segment("HKHSI", number, 1)?;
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
            }
            Self::Response {
                reader_id,
                manufacturer,
                device_class,
                model,
                firmware,
            } => {
                let reference = reference.ok_or(SecurityError::Field("segment reference"))?;
                let values = [
                    field(attribute(reader_id), 30)?,
                    field(attribute(manufacturer), 64)?,
                    field(attribute(device_class), 64)?,
                    field(attribute(model), 64)?,
                    field(attribute(firmware), 64)?,
                ];
                fields(
                    &mut w.segment_with_reference("HIHSI", number, 1, reference)?,
                    &values,
                );
            }
            Self::Parameters {
                header,
                reader_id_required,
                confirmation_required,
            } => {
                let reference = reference.ok_or(SecurityError::Field("segment reference"))?;
                header.validate()?;
                let mut s = w.segment_with_reference("HIHSIS", number, 1, reference)?;
                header.write(&mut s)?;
                s.deg()
                    .de(code(*reader_id_required))
                    .de(code(*confirmation_required));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, attribute, decode};
    use crate::{parse_message, wire::writer::MessageWriter};

    #[test]
    fn reader_segments_match_wire_fixtures() {
        for bytes in [
            b"HKHSI:7:1+G+private?+id+N'".as_slice(),
            b"HKHSI:7:1+S++J'",
            b"HIHSI:7:1:3++M\xfcller++M?:2+1.4'",
            b"HIHSIS:7:1:3+999+3+4+N:J'",
        ] {
            let segments = parse_message(bytes).expect("wire fixture");
            let reader = decode(&segments[0]).expect("reader fixture");
            match &reader {
                Reader::Generator {
                    reader_id,
                    confirmation,
                } => {
                    assert_eq!(reader_id.as_ref().expect("ID").reveal(), "private+id");
                    assert!(!format!("{reader:?}").contains("private"));
                    assert_eq!(*confirmation, Some(false));
                }
                Reader::Secoder { confirmation } => assert_eq!(*confirmation, Some(true)),
                Reader::Response {
                    reader_id,
                    manufacturer,
                    device_class,
                    model,
                    firmware,
                } => {
                    assert!(reader_id.is_none() && device_class.is_none());
                    assert_eq!(attribute(manufacturer), Some("M\u{fc}ller"));
                    assert_eq!(attribute(model), Some("M:2"));
                    assert_eq!(attribute(firmware), Some("1.4"));
                }
                Reader::Parameters {
                    header,
                    reader_id_required,
                    confirmation_required,
                } => {
                    assert_eq!(header.max_orders, 999);
                    assert!(!reader_id_required && *confirmation_required);
                }
            }
            let mut out = Vec::new();
            reader
                .write(
                    &mut MessageWriter::new(&mut out),
                    7,
                    segments[0].reference(),
                )
                .expect("encode fixture");
            assert_eq!(out, bytes);
        }
    }

    #[test]
    fn rejects_invalid_reader_fixtures() {
        for bytes in [
            b"HKHSI:1:2+G'".as_slice(),
            b"HKHSI:1:1+M'",
            b"HKHSI:1:1+S+private'",
            b"HKHSI:1:1+G++Y'",
            b"HKHSI:1:1+G+1234567890123456789012345678901'",
            b"HKHSI:1:1+G+@0@'",
            b"HIHSI:2:1:1++A:B'",
            b"HIHSI:2:1:1++++++extra'",
            b"HIHSIS:2:1:1+1+4+1+N:J'",
            b"HIHSIS:2:1:1+1+0+0+J'",
            b"HIHSIS:2:1:1+1+0+0+N:@1@J'",
            b"HIHSIS:2:1:1+1+0+0+J:X'",
        ] {
            let segments = parse_message(bytes).expect("parseable wire fixture");
            assert!(decode(&segments[0]).is_err());
        }
    }
}
