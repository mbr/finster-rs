//! Shared reader information layouts (PIN/TAN C.3.1.2 and Secoder D.1).

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::{Hihsi1, Hihsis1, Hkhsi1, layout::Layout, reference};
use crate::{
    security::{SecurityError, groups, pins::job, read_job, shape, text},
    segments::SegmentPayload,
    serde::value::{Body, Element, Group},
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
    parse_flag(&text(s, g, d, 1)?)
}

/// Parses a reader confirmation or reporting requirement.
fn parse_flag(value: &str) -> Result<bool, SecurityError> {
    match value {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("reader flag")),
    }
}

/// Encodes a yes/no code.
fn code(v: bool) -> &'static str {
    if v { "J" } else { "N" }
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

/// Maps an optional reader field to bounded FinTS alphanumeric text.
pub(super) struct Bounded<const MAX: usize>;

impl<const MAX: usize> Bounded<MAX> {
    /// Trims and validates a field before borrowing it for serialization.
    fn outbound(value: &Option<Secret<String>>) -> Result<Option<&str>, WriteError> {
        value
            .as_ref()
            .map(|secret| {
                let text = secret.reveal().trim_matches(' ');
                WireText::an_required(text, MAX, "reader information")?;
                Ok(text)
            })
            .transpose()
    }

    /// Requires canonical, unpadded reader text on input.
    fn inbound(value: Option<String>) -> Result<Option<Secret<String>>, WriteError> {
        value
            .map(|text| {
                if text.trim_matches(' ') != text {
                    return Err(WriteError::InvalidField("reader information"));
                }
                WireText::an_required(&text, MAX, "reader information")?;
                Ok(Secret::new(text))
            })
            .transpose()
    }

    /// Serializes an optional reader field as a scalar position.
    pub(super) fn serialize<S: Serializer>(
        value: &Option<Secret<String>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        Self::outbound(value)
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }

    /// Deserializes an optional scalar without exposing its contents in errors.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Secret<String>>, D::Error> {
        Self::inbound(Option::<String>::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}

impl Serialize for Hkhsi1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let fields = match self {
            Self::Generator {
                reader_id,
                confirmation,
            } => (
                'G',
                Bounded::<30>::outbound(reader_id).map_err(ser::Error::custom)?,
                confirmation,
            ),
            Self::Secoder { confirmation } => ('S', None, confirmation),
        };
        fields.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hkhsi1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (class, id, confirmation) =
            <(char, Option<String>, Option<bool>)>::deserialize(deserializer)?;
        match class {
            'G' => Ok(Self::Generator {
                reader_id: Bounded::<30>::inbound(id).map_err(de::Error::custom)?,
                confirmation,
            }),
            'S' if id.is_none() => Ok(Self::Secoder { confirmation }),
            'S' => Err(de::Error::custom("unexpected Secoder reader ID")),
            _ => Err(de::Error::custom("invalid reader class")),
        }
    }
}

impl Layout for Hihsis1 {
    fn to_body(&self) -> Result<Body, SecurityError> {
        let mut groups = Vec::from(job::encode(self.header));
        groups.push(Group(vec![
            Element::Text(code(self.reader_id_required).into()),
            Element::Text(code(self.confirmation_required).into()),
        ]));
        Ok(Body(groups))
    }

    fn from_body(Body(groups): Body) -> Result<Self, SecurityError> {
        let [_, _, _, Group(flags)] = groups.as_slice() else {
            return Err(SecurityError::Field("group count"));
        };
        let [Element::Text(id), Element::Text(confirmation)] = flags.as_slice() else {
            return Err(SecurityError::Field("reader flags"));
        };
        Ok(Self {
            header: job::decode(&groups[..3])?,
            reader_id_required: parse_flag(id)?,
            confirmation_required: parse_flag(confirmation)?,
        })
    }
}

impl SegmentPayload for Hkhsi1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HKHSI";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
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
            s.deg().de(code(*v).as_bytes());
        }
        Ok(())
    }
}

impl SegmentPayload for Hihsi1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HIHSI";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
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

impl SegmentPayload for Hihsis1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HIHSIS";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        reference(s, true)?;
        groups(s, 4, 4)?;
        shape(s, 3, 2, 2)?;
        Ok(Self {
            header: read_job(s)?,
            reader_id_required: flag(s, 3, 0)?,
            confirmation_required: flag(s, 3, 1)?,
        })
    }

    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.header.write(s);
        s.deg()
            .de(code(self.reader_id_required).as_bytes())
            .de(code(self.confirmation_required).as_bytes());
        Ok(())
    }
}
