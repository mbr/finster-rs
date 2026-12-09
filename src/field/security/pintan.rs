//! PIN management, TAN generator registration, synchronization and usage.
//!
//! Requests omit the segment reference; parameters reference `HKVVB` and
//! `HITAZ` references `HKTAZ`. Matching the reference to the actual request
//! requires dialog context.

use sec::Secret;

use crate::wire::writer::{WireText, WriteError};

pub mod account;
pub mod generator;
mod sync;
pub mod usage;

/// Maps the optional replacement PIN to a bounded, unpadded scalar.
pub(crate) mod replacement_pin {
    use ::serde::{Deserialize, Deserializer, Serializer, de, ser};
    use sec::Secret;

    use super::validate_secret;

    /// Writes a validated PIN without including its contents in errors.
    pub(crate) fn serialize<S: Serializer>(
        pin: &Option<Secret<String>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        if let Some(pin) = pin {
            validate_secret(pin, 99, "PIN").map_err(ser::Error::custom)?;
            s.serialize_some(pin.reveal())
        } else {
            s.serialize_none()
        }
    }

    /// Decodes and validates a PIN before returning the secret.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Secret<String>>, D::Error> {
        let pin = Option::<String>::deserialize(d)?.map(Secret::new);
        if let Some(pin) = &pin {
            validate_secret(pin, 99, "PIN").map_err(de::Error::custom)?;
        }
        Ok(pin)
    }
}

/// Checks a secret's repertoire and length without silently stripping spaces.
fn validate_secret(
    value: &Secret<String>,
    max: usize,
    field: &'static str,
) -> Result<(), WriteError> {
    let value = value.reveal();
    if value.trim_matches(' ') != value {
        return Err(WriteError::InvalidField(field));
    }
    WireText::an_required(value, max, field).map(|_| ())
}
