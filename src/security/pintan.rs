//! PIN management, TAN generator registration, synchronization and usage.
//!
//! Requests omit the segment reference; parameters reference `HKVVB` and
//! `HITAZ` references `HKTAZ`. Matching the reference to the actual request
//! requires dialog context.

use jiff::civil::Date;
use sec::Secret;

use super::{SecurityError, groups, read_job, shape, text};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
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

    use super::wire_secret;

    /// Writes a validated PIN without including its contents in errors.
    pub(super) fn serialize<S: Serializer>(
        pin: &Option<Secret<String>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        if let Some(pin) = pin {
            wire_secret(pin, 99, "PIN").map_err(ser::Error::custom)?;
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
            wire_secret(pin, 99, "PIN").map_err(de::Error::custom)?;
        }
        Ok(pin)
    }
}

impl SegmentPayload for Hkpae1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HKPAE";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        check_reference::<Self>(s)?;
        groups(s, 0, 1)?;
        if s.deg(0).is_some() {
            shape(s, 0, 0, 1)?;
        }
        Ok(Self {
            pin: optional(s, 0, 0, 99)?.map(Secret::new),
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if let Some(pin) = &self.pin {
            seg.deg().de(wire_secret(pin, 99, "PIN")?);
        }
        Ok(())
    }
}

/// Defines a PIN administration order without body fields.
macro_rules! pin_order {
    ($name:ident, $kind:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
        pub struct $name;

        impl SegmentPayload for $name {
            type DecodeError = SecurityError;
            const TYPE: &'static str = $kind;
            const VERSION: u16 = 1;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                check_reference::<Self>(s)?;
                groups(s, 0, 0)?;
                Ok(Self)
            }

            fn write(&self, _: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                Ok(())
            }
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
            type DecodeError = SecurityError;
            const TYPE: &'static str = $kind;
            const VERSION: u16 = 1;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                check_reference::<Self>(s)?;
                groups(s, 3, 3)?;
                Ok(Self {
                    header: read_job(s)?,
                })
            }

            fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                self.header.write(seg);
                Ok(())
            }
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

/// Checks the direction-specific header reference.
fn check_reference<T: SegmentPayload>(s: &ParsedSegment) -> Result<(), SecurityError> {
    if T::TYPE.starts_with("HI") != s.reference().is_some() {
        return Err(SecurityError::Field("segment reference"));
    }
    Ok(())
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
