//! PIN management, TAN generator registration, synchronization and usage.
//!
//! Requests omit the segment reference; parameters reference `HKVVB` and
//! `HITAZ` references `HKTAZ`. Matching the reference to the actual request
//! requires dialog context.

use jiff::civil::Date;
use sec::Secret;

use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::writer::{WireText, WriteError},
};

pub mod account;
pub mod generator;
mod sync;
pub mod usage;

generator::payloads!(Hktau1, Hitaus1, V1);
generator::payloads!(Hktau2, Hitaus2, V2);
generator::payloads!(Hktau3, Hitaus3, V3);

/// Synchronizes the bank's counter with the card's current counter.
#[derive(Clone, Debug)]
pub struct Hktsy1 {
    /// Application transaction counter displayed by the generator.
    pub atc: u32,
    /// TAN generated for the synchronization.
    pub tan: Secret<String>,
    /// Card identifier, present if requested by the bank parameters.
    pub card_number: Option<Secret<String>>,
    /// Card sequence identifier, independently requested by the bank.
    pub card_sequence: Option<Secret<String>>,
}

/// Specifies the data required by this bank for synchronization.
#[derive(Clone, Debug)]
pub struct Hitsys1 {
    /// Limits and signature requirements for the order.
    pub header: JobParameters,
    /// Whether the order must include a card identifier.
    pub require_card_number: bool,
    /// Whether the order must include the card sequence identifier.
    pub require_card_sequence: bool,
}

/// Requests all usage information with the original header-only order.
#[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hktaz1;

/// Requests usage information within optional date bounds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hktaz2 {
    /// First date to report.
    pub from: Option<Date>,
    /// Last date to report.
    pub until: Option<Date>,
}

/// Reports consumption for one TAN list in the original layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hitaz1 {
    /// List metadata and individual TANs.
    pub report: usage::Report,
}

/// Reports consumption for one TAN list with optional account details.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hitaz2 {
    /// List metadata and individual TANs.
    pub report: usage::Report,
}

/// Advertises limits for TAN usage orders in the original layout.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hitazs1 {
    /// Common parameter fields.
    pub header: JobParameters,
}

/// Advertises limits for TAN usage orders with optional date bounds.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hitazs2 {
    /// Common parameter fields.
    pub header: JobParameters,
}

/// Carries a replacement PIN for a PIN change order.
#[derive(::serde::Deserialize, ::serde::Serialize)]
pub struct Hkpae1 {
    /// New PIN, if supplied in the order.
    #[serde(with = "replacement_pin")]
    pub pin: Option<Secret<String>>,
}

/// Maps the optional replacement PIN to a bounded, unpadded scalar.
mod replacement_pin {
    use ::serde::{Deserialize, Deserializer, Serializer, de, ser};
    use sec::Secret;

    use super::validate_secret;

    /// Writes a validated PIN without including its contents in errors.
    pub(super) fn serialize<S: Serializer>(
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
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Secret<String>>, D::Error> {
        let pin = Option::<String>::deserialize(d)?.map(Secret::new);
        if let Some(pin) = &pin {
            validate_secret(pin, 99, "PIN").map_err(de::Error::custom)?;
        }
        Ok(pin)
    }
}

impl SegmentPayload for Hkpae1 {
    const TYPE: &'static str = "HKPAE";
    const VERSION: u16 = 1;
}

/// Defines a PIN administration order without body fields.
macro_rules! pin_order {
    ($name:ident, $kind:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        pub struct $name;

        impl SegmentPayload for $name {
            const TYPE: &'static str = $kind;
            const VERSION: u16 = 1;
        }
    };
}

pin_order!(Hkpsp1, "HKPSP", "Requests a PIN block.");
pin_order!(Hkpsa1, "HKPSA", "Requests removal of a PIN block.");

/// Defines a bank parameter segment for a PIN management order.
macro_rules! pin_parameters {
    ($name:ident, $kind:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        #[serde(transparent)]
        pub struct $name {
            /// Common business parameter fields.
            pub header: JobParameters,
        }

        impl SegmentPayload for $name {
            const TYPE: &'static str = $kind;
            const VERSION: u16 = 1;
        }
    };
}

pin_parameters!(Hipaes1, "HIPAES", "Advertises limits for changing the PIN.");
pin_parameters!(Hipsps1, "HIPSPS", "Advertises limits for blocking the PIN.");
pin_parameters!(
    Hipsas1,
    "HIPSAS",
    "Advertises limits for unblocking the PIN."
);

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
