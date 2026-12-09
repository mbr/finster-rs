//! Length-checked opaque binary fields of extension payloads.

use std::fmt;

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use crate::wire::{MAX_BINARY_LENGTH, writer::WriteError};

/// Represents one populated binary element, never an omitted value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Binary(pub Vec<u8>);

impl Binary {
    /// Emits borrowed bytes with the same constraints as the owned type.
    pub(super) fn serialize_slice<S: Serializer>(
        value: &[u8],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        Self::validate(value).map_err(ser::Error::custom)?;
        serializer.serialize_bytes(value)
    }

    /// Validates the unframed length before copying or framing bytes.
    fn validate(value: &[u8]) -> Result<(), WriteError> {
        if (1..=MAX_BINARY_LENGTH).contains(&value.len()) {
            Ok(())
        } else {
            Err(WriteError::InvalidField("VOP binary"))
        }
    }
}

impl Serialize for Binary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize_slice(&self.0, serializer)
    }
}

/// Borrows the contents of a populated binary element for serialization.
pub(super) struct BinaryRef<'a>(pub &'a [u8]);

impl Serialize for BinaryRef<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Binary::serialize_slice(self.0, serializer)
    }
}

/// Serializes a byte-vector field without cloning it.
pub(super) fn serialize<S: Serializer>(value: &[u8], s: S) -> Result<S::Ok, S::Error> {
    Binary::serialize_slice(value, s)
}

/// Deserializes a populated byte-vector field.
pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
    Ok(Binary::deserialize(d)?.0)
}

/// Receives binary data without accepting text or numeric sequences.
struct Bytes;

impl de::Visitor<'_> for Bytes {
    type Value = Binary;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a nonempty binary element")
    }

    fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Binary, E> {
        Binary::validate(value).map_err(E::custom)?;
        Ok(Binary(value.to_vec()))
    }
}

impl<'de> Deserialize<'de> for Binary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_bytes(Bytes)
    }
}
