//! Two-step TAN requests and responses (PIN/TAN B.5, versions 6 and 7).
//! Parameter-dependent requirements, such as a bank requesting an order hash,
//! must be checked against the negotiated method by the caller.

use jiff::civil::DateTime;
use sec::Secret;

use super::SecurityError;

mod account;
mod decode;
mod encode;

/// Releases of the two-step TAN layout supported here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Version {
    /// Classic two-step processes.
    V6 = 6,
    /// Adds decoupled status polling.
    V7 = 7,
}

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

/// Customer `HKTAN`. The actual TAN belongs in the signature, not here.
pub struct Hktan {
    /// Negotiated segment version.
    pub version: Version,
    /// Requested step.
    pub process: Process,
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

impl std::fmt::Debug for Hktan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hktan")
            .field("version", &self.version)
            .field("process", &self.process)
            .finish_non_exhaustive()
    }
}

impl Hktan {
    /// Creates a request without optional fields.
    pub fn new(version: Version, process: Process) -> Self {
        Self {
            version,
            process,
            order_type: None,
            account: None,
            order_hash: None,
            order_reference: None,
            further_tan: None,
            cancel: None,
            sms_account: None,
            challenge_class: None,
            parameters: Vec::new(),
            medium: None,
            reader_response: None,
        }
    }

    /// Checks process-dependent rules independent of the bank parameters.
    fn validate(&self) -> Result<(), SecurityError> {
        let p = self.process;
        if self.order_type.as_ref().is_some_and(|id| {
            !id.starts_with(['B', 'D', 'G', 'H', 'V', 'X'])
                || id.ends_with(' ')
                || id.chars().any(char::is_lowercase)
        }) {
            return Err(SecurityError::Field("order segment identifier"));
        }
        if (p == Process::Status && self.version != Version::V7)
            || (p == Process::Hash && self.order_type.is_none())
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
            return Err(SecurityError::Field("HKTAN process fields"));
        }
        Ok(())
    }
}

/// Bank `HITAN` challenge or acknowledgment.
#[derive(Debug)]
pub struct Hitan {
    /// Negotiated segment version.
    pub version: Version,
    /// Step being answered.
    pub process: Process,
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

impl Hitan {
    /// Checks context-free response dependencies.
    fn validate(&self) -> Result<(), SecurityError> {
        if (self.process == Process::Status && self.version != Version::V7)
            || (self.process != Process::Hash
                && (self.order_hash.is_some() || self.order_reference.is_none()))
            || (matches!(
                self.process,
                Process::Hash | Process::Additional | Process::Start
            ) && self.challenge.is_none())
        {
            return Err(SecurityError::Field("HITAN process fields"));
        }
        Ok(())
    }
}

/// Decoded two-step TAN payload. Header numbers remain on the parsed segment.
#[derive(Debug)]
pub enum Tan {
    /// Customer authorization request.
    Request(Box<Hktan>),
    /// Bank response.
    Response(Hitan),
}

/// Decodes the supported TAN segment layouts without consulting bank state.
pub fn decode(s: &crate::wire::ParsedSegment) -> Result<Tan, SecurityError> {
    decode::payload(s)
}
