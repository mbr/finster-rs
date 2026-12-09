//! Two-step TAN requests and responses (PIN/TAN B.5, versions 6 and 7).
//! Parameter-dependent requirements, such as a bank requesting an order hash,
//! must be checked against the negotiated method by the caller.

use jiff::civil::DateTime;
use sec::Secret;

use super::{SecurityError, groups};
use crate::{
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
};

mod account;
mod decode;
mod encode;
mod value;
mod value_encode;

/// Operation in a two-step process, not the method's security function.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Process {
    /// Request a challenge before sending the order.
    Hash,
    /// Submit authorization for a previously sent order.
    Submit,
    /// Request another signature.
    Additional,
    /// Submit the order alongside the challenge request.
    Start,
    /// Poll a decoupled authorization.
    Status,
}

/// International and/or domestic account identification (`kti`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Account {
    /// International account number.
    pub iban: Option<Secret<String>>,
    /// International bank identifier.
    pub bic: Option<Secret<String>>,
    /// Domestic account number.
    pub account: Option<Secret<String>>,
    /// Domestic subaccount designation.
    pub subaccount: Option<Secret<String>>,
    /// Numeric country code of the bank.
    pub country: Option<Secret<String>>,
    /// Domestic bank identifier.
    pub bank: Option<Secret<String>>,
}

/// Bidirectional reader's response to a challenge.
#[derive(Debug)]
pub struct ReaderResponse {
    /// Application transaction counter.
    pub atc: Secret<String>,
    /// Application cryptogram, EF_ID data, CVR and application version, in order.
    pub data: [Secret<Vec<u8>>; 4],
}

/// Order, challenge and reader data accompanying a customer TAN process step.
#[derive(Default)]
pub struct OrderDetails {
    /// Segment type to authorize.
    pub order_type: Option<String>,
    /// Ordering account.
    pub account: Option<Account>,
    /// Hash of the order bytes.
    pub order_hash: Option<Secret<Vec<u8>>>,
    /// Bank or customer order reference.
    pub order_reference: Option<Secret<String>>,
    /// Whether a further signature will follow.
    pub further_tan: Option<bool>,
    /// Whether to cancel the referenced order.
    pub cancel: Option<bool>,
    /// Account for SMS charges.
    pub sms_account: Option<Account>,
    /// Method-specific challenge class.
    pub challenge_class: Option<u32>,
    /// Positional parameters for the challenge class.
    pub parameters: Vec<Option<Secret<String>>>,
    /// Designated TAN medium.
    pub medium: Option<Secret<String>>,
    /// Reader data from bidirectional coupling.
    pub reader_response: Option<ReaderResponse>,
}

impl std::fmt::Debug for OrderDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrderDetails").finish_non_exhaustive()
    }
}

impl OrderDetails {
    /// Checks process-dependent rules independent of the bank parameters.
    fn validate(&self, p: Process) -> Result<(), &'static str> {
        if self.order_type.as_ref().is_some_and(|id| {
            !id.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
                || id.ends_with(' ')
                || id.chars().any(char::is_lowercase)
        }) {
            return Err("order segment identifier");
        }
        if (p == Process::Hash && self.order_type.is_none())
            || (p != Process::Hash
                && (self.account.is_some()
                    || self.order_hash.is_some()
                    || self.challenge_class.is_some()))
            || (!self.parameters.is_empty() && self.challenge_class.is_none())
            || self.parameters.len() > 9
            || self.parameters.last().is_some_and(Option::is_none)
            || (p == Process::Hash && self.reader_response.is_some())
            || (matches!(p, Process::Submit | Process::Additional | Process::Status)
                && self.order_reference.is_none())
            || (self.further_tan.is_some()
                != matches!(p, Process::Hash | Process::Submit | Process::Status))
            || (self.cancel.is_some() && p != Process::Submit)
        {
            return Err("HKTAN process fields");
        }
        Ok(())
    }
}

/// Challenge and acknowledgment data supplied by the bank.
#[derive(Debug, Default)]
pub struct ChallengeDetails {
    /// Echoed order hash.
    pub order_hash: Option<Secret<Vec<u8>>>,
    /// Reference needed for subsequent authorization.
    pub order_reference: Option<Secret<String>>,
    /// Display text, including any method-specific markup.
    pub challenge: Option<Secret<String>>,
    /// Opaque binary HHD_UC challenge.
    pub hhd_uc: Option<Secret<Vec<u8>>>,
    /// Expiration in bank-local time.
    pub expires: Option<DateTime>,
    /// Medium selected by the bank.
    pub medium: Option<Secret<String>>,
}

impl ChallengeDetails {
    /// Checks context-free response dependencies.
    fn validate(&self, process: Process) -> Result<(), &'static str> {
        if (process != Process::Hash
            && (self.order_hash.is_some() || self.order_reference.is_none()))
            || (matches!(
                process,
                Process::Hash | Process::Additional | Process::Start
            ) && self.challenge.is_none())
        {
            return Err("HITAN process fields");
        }
        Ok(())
    }
}

/// Defines a TAN payload with a fixed identifier, version and header policy.
macro_rules! payload {
    ($name:ident, $id:literal, $v:literal, $details:ty, $reference:literal, $groups:literal) => {
        #[doc = concat!("Carries the `", $id, "` version ", $v, " body.")]
        #[derive(Debug)]
        pub struct $name {
            /// Step in the two-step authorization process.
            pub process: Process,
            /// Step-dependent fields in wire order.
            pub details: $details,
        }

        impl $name {
            /// Checks version-specific process availability and field dependencies.
            fn validate(&self) -> Result<(), &'static str> {
                if Self::VERSION < 7 && self.process == Process::Status {
                    return Err("TAN process");
                }
                self.details.validate(self.process)
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.validate().map_err(serde::ser::Error::custom)?;
                self.details
                    .body(self.process)
                    .map_err(serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let body = crate::serde::value::Body::deserialize(deserializer)?;
                if body.0.len() > $groups {
                    return Err(serde::de::Error::custom("TAN group count"));
                }
                let process = value::process(&body).map_err(serde::de::Error::custom)?;
                let details = <$details>::from_value(&body).map_err(serde::de::Error::custom)?;
                let result = Self { process, details };
                result.validate().map_err(serde::de::Error::custom)?;
                Ok(result)
            }
        }

        impl SegmentPayload for $name {
            type DecodeError = SecurityError;
            const TYPE: &'static str = $id;
            const VERSION: u16 = $v;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                if s.reference().is_some() != $reference {
                    return Err(SecurityError::Field("TAN header reference"));
                }
                groups(s, 1, $groups)?;
                let process = decode::process(s)?;
                let details = <$details>::decode(s)?;
                let result = Self { process, details };
                result.validate().map_err(SecurityError::Field)?;
                Ok(result)
            }

            fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                self.validate().map_err(WriteError::InvalidField)?;
                self.details.write(self.process, seg)
            }
        }
    };
}

payload!(Hktan6, "HKTAN", 6, OrderDetails, false, 12);
payload!(Hktan7, "HKTAN", 7, OrderDetails, false, 12);
payload!(Hitan6, "HITAN", 6, ChallengeDetails, true, 7);
payload!(Hitan7, "HITAN", 7, ChallengeDetails, true, 7);
