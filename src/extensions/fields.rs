//! Scalar constraints shared by positional extension fields.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use crate::{
    field::job::{JobParameters, SecurityClass},
    wire::writer::{WireText, WriteError},
};

/// Maps three job limits followed by a job-specific parameter group.
#[derive(Deserialize, Serialize)]
pub(super) struct Bpd<T> {
    /// Maximum orders per message.
    max: u16,
    /// Required signature count.
    signatures: u8,
    /// Advertised security class.
    class: SecurityClass,
    /// Job-specific parameters.
    pub(super) params: T,
}

impl<T> Bpd<T> {
    /// Expands validated job limits into consecutive scalar groups.
    pub(super) fn new(job: JobParameters, params: T) -> Self {
        Self {
            max: job.max_orders(),
            signatures: job.min_signatures(),
            class: job.security_class,
            params,
        }
    }

    /// Checks the numeric limits of the job prefix.
    pub(super) fn job(&self) -> Result<JobParameters, WriteError> {
        JobParameters::new(self.max, self.signatures, self.class)
    }
}

/// Adapts a required text field with an unescaped Latin-1 length limit.
pub(super) struct Bounded<const MAX: usize>;

impl<const MAX: usize> Bounded<MAX> {
    /// Rejects empty and overlong values after the wire trimming rule.
    fn validate(text: &str) -> Result<(), WriteError> {
        WireText::an_required(text, MAX, "extension text").map(|_| ())
    }

    /// Writes a validated text element.
    pub(super) fn serialize<S: Serializer>(text: &str, s: S) -> Result<S::Ok, S::Error> {
        Self::validate(text).map_err(ser::Error::custom)?;
        s.serialize_str(text.trim_matches(' '))
    }

    /// Reads a canonical text element.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let text = String::deserialize(d)?;
        Self::validate(&text).map_err(de::Error::custom)?;
        Ok(text)
    }
}

/// Adapts an optional bounded alphanumeric field.
pub(super) struct OptionalText<const MAX: usize>;

impl<const MAX: usize> OptionalText<MAX> {
    /// Preserves a missing slot and validates populated text.
    pub(super) fn serialize<S: Serializer>(
        value: &Option<String>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        if let Some(text) = value {
            Bounded::<MAX>::serialize(text, s)
        } else {
            s.serialize_none()
        }
    }

    /// Validates the width of present values.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
        let value = Option::<String>::deserialize(d)?;
        if let Some(text) = &value {
            Bounded::<MAX>::validate(text).map_err(de::Error::custom)?;
        }
        Ok(value)
    }
}

/// Adapts the optional positive four-digit page limit.
pub(super) struct PageSize;

impl PageSize {
    /// Enforces the same bound in both directions.
    fn check(value: Option<u16>) -> Result<Option<u16>, WriteError> {
        if value.is_some_and(|n| !(1..=9999).contains(&n)) {
            return Err(WriteError::InvalidField("maximum entries"));
        }
        Ok(value)
    }

    /// Writes an optional page limit.
    pub(super) fn serialize<S: Serializer>(value: &Option<u16>, s: S) -> Result<S::Ok, S::Error> {
        Self::check(*value)
            .map_err(ser::Error::custom)?
            .serialize(s)
    }

    /// Reads an optional page limit.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u16>, D::Error> {
        Self::check(Option::deserialize(d)?).map_err(de::Error::custom)
    }
}
