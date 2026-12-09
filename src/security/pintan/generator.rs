//! Encodes and decodes TAN-medium registration orders and bank parameters.
//!
//! For `HITAUS` v3 the PIN/TAN C.3.2 header table repeats v2. The
//! segment index F and the referenced parameter group both identify v3.

mod order;
pub(super) mod parameters;

use jiff::civil::Date;
use sec::Secret;

use super::account::{Account, Layout};
use crate::wire::writer::{WireText, WriteError};

/// Identifies a registration layout from the PIN/TAN segment index.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Version {
    /// Original generator/list layout.
    V1 = 1,
    /// Adds domestic account and card details.
    V2,
    /// Supports international accounts, ICCSN and additional media.
    V3,
}

/// Identifies a TAN medium for activation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Medium {
    /// Any medium.
    All,
    /// Printed TAN list.
    List,
    /// Card-based generator.
    Generator,
    /// Mobile TAN.
    Mobile,
    /// Secoder reader.
    Secoder,
    /// Bilateral medium.
    Bilateral,
}

impl Medium {
    /// Returns the FinTS class code.
    fn code(self) -> &'static str {
        match self {
            Self::All => "A",
            Self::List => "L",
            Self::Generator => "G",
            Self::Mobile => "M",
            Self::Secoder => "S",
            Self::Bilateral => "B",
        }
    }
}

impl Version {
    /// Selects the account layout when the version carries account details.
    fn account_layout(self) -> Layout {
        if self == Self::V3 {
            Layout::International
        } else {
            Layout::Domestic
        }
    }
}

/// Selects and optionally authenticates the medium to activate.
pub struct Registration {
    /// Requested class of medium.
    pub medium: Medium,
    /// Number printed on the generator card.
    pub card: Option<String>,
    /// Card sequence identifier.
    pub sequence: Option<String>,
    /// Bank-specific card type.
    pub card_type: Option<u8>,
    /// Account associated with the medium.
    pub account: Option<Account>,
    /// First day of validity.
    pub valid_from: Option<Date>,
    /// Last day of validity.
    pub valid_until: Option<Date>,
    /// Chip serial number.
    pub iccsn: Option<u64>,
    /// TAN list identifier.
    pub list: Option<String>,
    /// Transaction counter authenticated by the TAN.
    pub atc: Option<u32>,
    /// TAN confirming the counter.
    pub tan: Option<Secret<String>>,
}

/// Describes the bank's registration requirements.
pub struct Requirements {
    /// Requires the list number for a list registration.
    pub list: bool,
    /// Requires a card sequence identifier.
    pub sequence: bool,
    /// Requires an ATC and TAN pair.
    pub atc_tan: bool,
    /// Requires the account for a generator registration (version 3).
    pub account: bool,
    /// Permitted card types; an empty list disables card type input.
    pub card_types: Vec<u8>,
}

/// Defines versioned registration payloads in the PIN/TAN module.
macro_rules! payloads {
    ($order:ident, $params:ident, $v:ident) => {
        /// Selects and authenticates a TAN medium for activation.
        pub struct $order {
            /// Medium selection and authentication data.
            pub registration: generator::Registration,
        }

        impl ::serde::Serialize for $order {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.registration
                    .to_body(generator::Version::$v)
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $order {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let body = $crate::serde::value::Body::deserialize(deserializer)?;
                Ok(Self {
                    registration: generator::Registration::from_body(body, generator::Version::$v)
                        .map_err(::serde::de::Error::custom)?,
                })
            }
        }

        impl $crate::segments::SegmentPayload for $order {
            const TYPE: &'static str = "HKTAU";
            const VERSION: u16 = generator::Version::$v as u16;
        }

        /// Describes the bank's TAN registration limits and requirements.
        pub struct $params {
            /// Common job parameters.
            pub job: $crate::field::job::JobParameters,
            /// Registration-specific settings.
            pub requirements: generator::Requirements,
        }

        impl ::serde::Serialize for $params {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                generator::parameters::serialize(
                    &self.job,
                    &self.requirements,
                    generator::Version::$v,
                    serializer,
                )
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $params {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let (job, requirements) =
                    generator::parameters::deserialize(generator::Version::$v, deserializer)?;
                Ok(Self { job, requirements })
            }
        }

        impl $crate::segments::SegmentPayload for $params {
            const TYPE: &'static str = "HITAUS";
            const VERSION: u16 = generator::Version::$v as u16;
        }
    };
}

pub(super) use payloads;

/// Checks that encoding preserves the exact value and fits the field.
fn checked(value: Option<&str>, max: usize) -> Result<(), WriteError> {
    if let Some(v) = value {
        if v.trim_matches(' ') != v {
            return Err(WriteError::InvalidField("text"));
        }
        WireText::an_required(v, max, "text")?;
    }
    Ok(())
}

impl Registration {
    /// Checks version and class restrictions independent of negotiated bank parameters.
    fn validate(&self, v: Version) -> Result<(), WriteError> {
        let generator = self.medium == Medium::Generator;
        let enhanced = self.card_type.is_some()
            || self.account.is_some()
            || self.valid_from.is_some()
            || self.valid_until.is_some();
        if (v != Version::V3 && !matches!(self.medium, Medium::Generator | Medium::List))
            || self.card.is_some() != generator
            || (!generator
                && (self.sequence.is_some()
                    || self.card_type.is_some()
                    || self.valid_from.is_some()
                    || self.valid_until.is_some()
                    || self.iccsn.is_some()
                    || self.atc.is_some()
                    || (self.account.is_some() && v != Version::V3)))
            || (self.medium != Medium::List && self.list.is_some())
            || self.atc.is_some() != self.tan.is_some()
            || (v == Version::V1 && enhanced)
            || (v != Version::V3 && self.iccsn.is_some())
        {
            return Err(WriteError::InvalidField("registration layout"));
        }
        if self.card_type.is_some_and(|n| n > 99)
            || self.iccsn.is_some_and(|n| n >= 10_000_000_000_000_000_000)
            || self.atc.is_some_and(|n| n > 99_999)
            || [self.valid_from, self.valid_until]
                .into_iter()
                .flatten()
                .any(|d| d.year() < 0)
        {
            return Err(WriteError::InvalidField("registration range"));
        }
        for (value, max) in [
            (self.card.as_deref(), 30),
            (self.sequence.as_deref(), 30),
            (self.list.as_deref(), 20),
            (self.tan.as_ref().map(|t| t.reveal().as_str()), 99),
        ] {
            checked(value, max)?;
        }
        if let Some(a) = &self.account {
            a.validate(v.account_layout())?;
        }
        Ok(())
    }
}
