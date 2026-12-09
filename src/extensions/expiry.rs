//! Positional representations of the bank-local validity timestamp.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::Expiry;
use crate::{
    serde::value::{Element, Group},
    wire::writer::WriteError,
};

impl Expiry {
    /// Constructs the populated group in a variable-layout payload.
    pub(super) fn to_group(self) -> Result<Group, WriteError> {
        let (date, time) = self.fields()?;
        let mut elements = vec![Element::Text(date)];
        elements.extend(time.map(Element::Text));
        Ok(Group(elements))
    }

    /// Reads a populated group, rejecting binary and surplus fields.
    pub(super) fn from_group(group: &Group) -> Result<Self, WriteError> {
        match group.0.as_slice() {
            [Element::Text(date)] | [Element::Text(date), Element::Omitted] => {
                Self::from_fields(date.as_bytes(), None)
            }
            [Element::Text(date), Element::Text(time)] => {
                Self::from_fields(date.as_bytes(), Some(time.as_bytes()))
            }
            _ => Err(WriteError::InvalidField("expiry timestamp")),
        }
    }
}

impl Serialize for Expiry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.fields()
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Expiry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (date, time) = <(String, Option<String>)>::deserialize(deserializer)?;
        Self::from_fields(date.as_bytes(), time.as_deref().map(str::as_bytes))
            .map_err(de::Error::custom)
    }
}
