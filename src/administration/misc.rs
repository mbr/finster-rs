//! Dialog administration and communication access (Formals C.3, C.4, C.8, I.5).

mod codec;

use super::NumberedPayload;
use crate::{
    field::{BankId, job::JobParameters},
    segments::SegmentPayload,
    wire::writer::{WireText, WriteError},
};

/// Communication access with the service-dependent fields from Formals F.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Access {
    /// Legacy service still defined in version 2 of the parameter group.
    TOnline {
        /// Dial-in address.
        address: String,
        /// Additional address component.
        suffix: String,
    },
    /// TCP/IP access with a transport filter.
    Tcp {
        /// Host address.
        address: String,
        /// Filter identifier, `MIM` or `UUE`.
        filter: String,
        /// Negotiated filter version.
        version: Option<u16>,
    },
    /// HTTPS service address.
    Https(String),
}

/// Customer identification (`HKIDN:2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkidn2 {
    /// Requested institution.
    pub bank: BankId,
    /// Customer role identifier.
    pub customer: String,
    /// Customer system identifier.
    pub system: String,
    /// Whether a system ID is required.
    pub system_required: bool,
}

impl NumberedPayload for Hkidn2 {}
impl SegmentPayload for Hkidn2 {
    const TYPE: &'static str = "HKIDN";
    const VERSION: u16 = 2;
}

/// Processing preparation (`HKVVB:3`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkvvb3 {
    /// Cached bank parameter version.
    pub bpd: u16,
    /// Cached user parameter version.
    pub upd: u16,
    /// Requested dialog language; zero requests the bank default.
    pub language: u16,
    /// Registered product name.
    pub product: String,
    /// Product version.
    pub version: String,
}

impl NumberedPayload for Hkvvb3 {}
impl SegmentPayload for Hkvvb3 {
    const TYPE: &'static str = "HKVVB";
    const VERSION: u16 = 3;
}

/// Synchronization request (`HKSYN:3`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hksyn3 {
    /// Requested synchronization mode (0 through 2).
    #[serde(with = "sync_mode")]
    pub mode: u16,
}

impl NumberedPayload for Hksyn3 {}
impl SegmentPayload for Hksyn3 {
    const TYPE: &'static str = "HKSYN";
    const VERSION: u16 = 3;
}

/// Validates the synchronization mode without changing its numeric wire type.
mod sync_mode {
    use ::serde::{Deserialize, Deserializer, Serializer, de, ser};

    use crate::wire::writer::WriteError;

    /// Checks the synchronization mode domain.
    fn validate(mode: u16) -> Result<(), WriteError> {
        if mode > 2 {
            return Err(WriteError::InvalidField("synchronization mode"));
        }
        Ok(())
    }

    /// Writes a checked mode as an unsigned number.
    pub(super) fn serialize<S: Serializer>(mode: &u16, serializer: S) -> Result<S::Ok, S::Error> {
        validate(*mode).map_err(ser::Error::custom)?;
        serializer.serialize_u16(*mode)
    }

    /// Reads an unsigned number and checks its synchronization domain.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
        let mode = u16::deserialize(deserializer)?;
        validate(mode).map_err(de::Error::custom)?;
        Ok(mode)
    }
}

/// End the named dialog (`HKEND:1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkend1 {
    /// Identifier of the dialog to close.
    pub id: String,
}

impl NumberedPayload for Hkend1 {}
impl SegmentPayload for Hkend1 {
    const TYPE: &'static str = "HKEND";
    const VERSION: u16 = 1;
}

/// Bank announcement (`HIKIM:2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hikim2 {
    /// Message subject.
    pub subject: String,
    /// Message body, preserving whitespace.
    pub text: String,
}

impl NumberedPayload for Hikim2 {}
impl SegmentPayload for Hikim2 {
    const TYPE: &'static str = "HIKIM";
    const VERSION: u16 = 2;

    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_none()
    }
}

/// Request access details (`HKKOM:4`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkkom4 {
    /// Inclusive lower institution bound.
    pub from: Option<BankId>,
    /// Inclusive upper institution bound.
    pub to: Option<BankId>,
    /// Maximum entries in the reply.
    pub limit: Option<u16>,
    /// Continuation value returned by the bank.
    pub continuation: Option<String>,
}

impl NumberedPayload for Hkkom4 {}
impl SegmentPayload for Hkkom4 {
    const TYPE: &'static str = "HKKOM";
    const VERSION: u16 = 4;
}

/// Bank access details (`HIKOM:4`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hikom4 {
    /// Institution serving the listed addresses.
    pub bank: BankId,
    /// Bank's standard language (1..=3).
    pub language: u16,
    /// Offered communication services, in transmitted order.
    pub access: Vec<Access>,
}

impl NumberedPayload for Hikom4 {}
impl SegmentPayload for Hikom4 {
    const TYPE: &'static str = "HIKOM";
    const VERSION: u16 = 4;
}

/// Communication request parameters (`HIKOMS:4`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hikoms4 {
    /// Common job parameters.
    pub job: JobParameters,
}

impl NumberedPayload for Hikoms4 {}
impl SegmentPayload for Hikoms4 {
    const TYPE: &'static str = "HIKOMS";
    const VERSION: u16 = 4;
}

/// Validates a required Latin-1 field in its on-wire (already trimmed) form.
fn text(value: &str, max: usize, multiline: bool) -> Result<(), WriteError> {
    if value.is_empty()
        || value.chars().count() > max
        || (!multiline && value.trim_matches(' ') != value)
    {
        return Err(WriteError::InvalidField("text length or padding"));
    }
    if multiline {
        WireText::txt_untrimmed(value)?;
    } else {
        WireText::an(value)?;
    }
    Ok(())
}

/// Checks the country-specific code and the domestic BLZ convention.
fn validate_bank(bank: &BankId) -> Result<(), WriteError> {
    bank.validate_german_blz()
        .map_err(|_| WriteError::InvalidField("BLZ"))?;
    if let Some(code) = &bank.code {
        text(code, 30, false)?;
    }
    Ok(())
}

impl Hkidn2 {
    /// Checks identification fields in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        validate_bank(&self.bank)?;
        text(&self.customer, 30, false)?;
        text(&self.system, 30, false)?;
        Ok(())
    }
}

impl Hkvvb3 {
    /// Checks preparation fields in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        if self.bpd > 999 || self.upd > 999 || self.language > 3 {
            return Err(WriteError::InvalidField("processing preparation"));
        }
        text(&self.product, 25, false)?;
        text(&self.version, 5, false)?;
        Ok(())
    }
}

impl Hkend1 {
    /// Checks the dialog identifier in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        text(&self.id, 30, false)
    }
}

impl Hikim2 {
    /// Checks announcement text in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        text(&self.subject, 35, false)?;
        text(&self.text, 2048, true)
    }
}

impl Hkkom4 {
    /// Checks access request constraints in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        let Self {
            from,
            to,
            limit,
            continuation,
        } = self;
        for bank in [from, to].into_iter().flatten() {
            validate_bank(bank)?;
        }
        if let (Some(a), Some(b)) = (from, to)
            && (a.country != b.country || a.code > b.code)
        {
            return Err(WriteError::InvalidField("institution range"));
        }
        if limit.is_some_and(|v| !(1..=9999).contains(&v)) {
            return Err(WriteError::InvalidField("entry limit"));
        }
        if let Some(v) = continuation {
            text(v, 35, false)?;
        }
        Ok(())
    }
}

impl Hikom4 {
    /// Checks service and filter constraints in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        let Self {
            bank,
            language,
            access,
        } = self;
        validate_bank(bank)?;
        if !(1..=3).contains(language) || !(1..=9).contains(&access.len()) {
            return Err(WriteError::InvalidField("communication access"));
        }
        let mut bank_filter = None;
        for item in access {
            let address = match item {
                Access::Https(v) => v,
                Access::TOnline { address, suffix } => {
                    text(suffix, 512, false)?;
                    address
                }
                Access::Tcp {
                    address,
                    filter,
                    version,
                } => {
                    if !matches!(filter.as_str(), "MIM" | "UUE")
                        || version.is_some_and(|v| v > 999)
                        || bank_filter.replace(filter).is_some_and(|f| f != filter)
                    {
                        return Err(WriteError::InvalidField("filter"));
                    }
                    address
                }
            };
            text(address, 512, false)?;
        }
        Ok(())
    }
}
