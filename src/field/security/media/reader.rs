//! Shared reader information layouts (PIN/TAN C.3.1.2 and Secoder D.1).

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::layout::Layout;
use crate::{
    field::security::{SecurityError, pins::job},
    segments::{
        SegmentPayload,
        hi::{Hihsi1, Hihsis1},
        hk::Hkhsi1,
    },
    serde::value::{Body, Element, Group},
    wire::writer::{WireText, WriteError},
};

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

/// Maps an optional reader field to bounded FinTS alphanumeric text.
pub(crate) struct Bounded<const MAX: usize>;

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
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<Secret<String>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        Self::outbound(value)
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }

    /// Deserializes an optional scalar without exposing its contents in errors.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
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
    const TYPE: &'static str = "HKHSI";
    const VERSION: u16 = 1;
}

impl SegmentPayload for Hihsi1 {
    const TYPE: &'static str = "HIHSI";
    const VERSION: u16 = 1;
}

impl SegmentPayload for Hihsis1 {
    const TYPE: &'static str = "HIHSIS";
    const VERSION: u16 = 1;
}
