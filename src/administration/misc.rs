//! Dialog administration and communication access (Formals C.3, C.4, C.8, I.5).

mod codec;

use thiserror::Error;

use super::NumberedPayload;
use crate::{
    field::{BankId, job::JobParameters},
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Errors in administrative segment framing or payloads.
#[derive(Debug, Eq, Error, PartialEq)]
pub enum MiscError {
    /// A segment or group contains unexpected fields.
    #[error("invalid administrative segment layout")]
    Layout,
    /// A field violates its format or domain.
    #[error("invalid administrative field: {0}")]
    Field(&'static str),
    /// A segment reference is missing or forbidden.
    #[error("invalid administrative reference")]
    Reference,
    /// The common wire writer could not encode the header or body.
    #[error("cannot encode administrative segment")]
    Wire(#[source] WriteError),
}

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

/// Synchronization request (`HKSYN:3`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hksyn3 {
    /// Requested synchronization mode (0 through 2).
    #[serde(with = "sync_mode")]
    pub mode: u16,
}

/// Validates the synchronization mode without changing its numeric wire type.
mod sync_mode {
    use ::serde::{Deserialize, Deserializer, Serializer, de, ser};

    use crate::wire::writer::WriteError;

    /// Checks the domain shared by the wire codecs.
    pub(super) fn validate(mode: u16) -> Result<(), WriteError> {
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

/// Bank announcement (`HIKIM:2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hikim2 {
    /// Message subject.
    pub subject: String,
    /// Message body, preserving whitespace.
    pub text: String,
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

/// Communication request parameters (`HIKOMS:4`).
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
#[serde(transparent)]
pub struct Hikoms4 {
    /// Common job parameters.
    pub job: JobParameters,
}

/// Checks the payload's maximum group count and reference policy.
fn layout<T: NumberedPayload>(s: &ParsedSegment, max: usize) -> Result<(), MiscError> {
    if s.deg(max).is_some() {
        return Err(MiscError::Layout);
    }
    if s.reference().is_some() != T::REQUIRES_REFERENCE {
        return Err(MiscError::Reference);
    }
    Ok(())
}

/// Reads scalar or composite text groups, rejecting binary framing before
/// interpreting empty fields as omissions.
fn group(segment: &ParsedSegment, i: usize, max: usize) -> Result<Vec<Option<String>>, MiscError> {
    let Some(g) = segment.deg(i) else {
        return Ok(Vec::new());
    };
    if g.0.len() > max {
        return Err(MiscError::Layout);
    }
    g.0.iter()
        .enumerate()
        .map(|(j, de)| {
            if segment.is_binary(i, j) {
                return Err(MiscError::Field("binary in text field"));
            }
            if de.0.len() > 2048 {
                return Err(MiscError::Field("oversized text field"));
            }
            Ok((!de.0.is_empty()).then(|| de.0.iter().copied().map(char::from).collect()))
        })
        .collect()
}

/// Retrieves an optional scalar without losing its group boundary.
fn scalar(s: &ParsedSegment, i: usize) -> Result<Option<String>, MiscError> {
    Ok(group(s, i, 1)?.pop().flatten())
}

/// Parses unsigned `num` without accepting signs or redundant leading zeroes.
fn number(s: &str) -> Result<u16, MiscError> {
    if s.len() > 1 && s.starts_with('0') || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(MiscError::Field("num"));
    }
    s.parse().map_err(|_| MiscError::Field("num"))
}

/// Parses a possibly omitted institution group.
fn bank(s: &ParsedSegment, i: usize) -> Result<Option<BankId>, MiscError> {
    let mut fields = group(s, i, 2)?.into_iter();
    match (fields.next().flatten(), fields.next().flatten()) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(MiscError::Field("country")),
        (Some(country), code) => Ok(Some(BankId {
            country: country.parse().map_err(|_| MiscError::Field("country"))?,
            code,
        })),
    }
}

/// Parses one communication parameter group, including explicit empty tails.
fn access(s: &ParsedSegment, i: usize) -> Result<Access, MiscError> {
    let mut fields = group(s, i, 5)?.into_iter();
    let mut next = || fields.next().flatten();
    let service = next();
    let address = next().ok_or(MiscError::Field("address"))?;
    match (service.as_deref(), next(), next(), next()) {
        (Some("1"), Some(suffix), None, None) => Ok(Access::TOnline { address, suffix }),
        (Some("2"), None, Some(filter), version) => Ok(Access::Tcp {
            address,
            filter,
            version: version.as_deref().map(number).transpose()?,
        }),
        (Some("3"), None, None, None) => Ok(Access::Https(address)),
        _ => Err(MiscError::Field("communication parameters")),
    }
}

/// Validates a required Latin-1 field in its on-wire (already trimmed) form.
fn text(value: &str, max: usize, multiline: bool) -> Result<WireText<'_>, WriteError> {
    if value.is_empty()
        || value.chars().count() > max
        || (!multiline && value.trim_matches(' ') != value)
    {
        return Err(WriteError::InvalidField("text length or padding"));
    }
    if multiline {
        WireText::txt_untrimmed(value)
    } else {
        WireText::an(value)
    }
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

/// Appends a checked institution group.
fn write_bank(bank: &BankId, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
    let mut g = s.deg();
    g.de(bank.country.as_str().as_bytes());
    if let Some(code) = &bank.code {
        g.de(text(code, 30, false)?);
    }
    Ok(())
}

/// Reads a required scalar text field.
fn required(s: &ParsedSegment, i: usize) -> Result<String, MiscError> {
    scalar(s, i)?.ok_or(MiscError::Field("required scalar"))
}

/// Reads a required scalar number.
fn num(s: &ParsedSegment, i: usize) -> Result<u16, MiscError> {
    number(&required(s, i)?)
}

impl NumberedPayload for Hkidn2 {
    const REQUIRES_REFERENCE: bool = false;
}
impl SegmentPayload for Hkidn2 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HKIDN";
    const VERSION: u16 = 2;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        write_bank(&self.bank, s)?;
        s.deg().de(WireText::an(&self.customer)?);
        s.deg().de(WireText::an(&self.system)?);
        s.deg().de(u16::from(self.system_required));
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 4)?;
        let body = Self {
            bank: bank(s, 0)?.ok_or(MiscError::Field("bank"))?,
            customer: required(s, 1)?,
            system: required(s, 2)?,
            system_required: match num(s, 3)? {
                0 => false,
                1 => true,
                _ => return Err(MiscError::Field("system status")),
            },
        };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hkvvb3 {
    const REQUIRES_REFERENCE: bool = false;
}
impl SegmentPayload for Hkvvb3 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HKVVB";
    const VERSION: u16 = 3;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        for n in [self.bpd, self.upd, self.language] {
            s.deg().de(n);
        }
        s.deg().de(WireText::an(&self.product)?);
        s.deg().de(WireText::an(&self.version)?);
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 5)?;
        let body = Self {
            bpd: num(s, 0)?,
            upd: num(s, 1)?,
            language: num(s, 2)?,
            product: required(s, 3)?,
            version: required(s, 4)?,
        };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hksyn3 {
    const REQUIRES_REFERENCE: bool = false;
}
impl SegmentPayload for Hksyn3 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HKSYN";
    const VERSION: u16 = 3;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        s.deg().de(self.mode);
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 1)?;
        let body = Self { mode: num(s, 0)? };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hkend1 {
    const REQUIRES_REFERENCE: bool = false;
}
impl SegmentPayload for Hkend1 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HKEND";
    const VERSION: u16 = 1;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        s.deg().de(WireText::an(&self.id)?);
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 1)?;
        let body = Self {
            id: required(s, 0)?,
        };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hikim2 {
    const REQUIRES_REFERENCE: bool = false;
}
impl SegmentPayload for Hikim2 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HIKIM";
    const VERSION: u16 = 2;

    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_none()
    }

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        s.deg().de(WireText::an(&self.subject)?);
        s.deg().de(WireText::txt_untrimmed(&self.text)?);
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 2)?;
        let body = Self {
            subject: required(s, 0)?,
            text: required(s, 1)?,
        };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hkkom4 {
    const REQUIRES_REFERENCE: bool = false;
}
impl SegmentPayload for Hkkom4 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HKKOM";
    const VERSION: u16 = 4;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        let Self {
            from,
            to,
            limit,
            continuation,
        } = self;
        for (b, needed) in [
            (
                from,
                to.is_some() || limit.is_some() || continuation.is_some(),
            ),
            (to, limit.is_some() || continuation.is_some()),
        ] {
            if let Some(b) = b {
                write_bank(b, s)?;
            } else if needed {
                s.deg();
            }
        }
        if let Some(n) = limit {
            s.deg().de(*n);
        } else if continuation.is_some() {
            s.deg();
        }
        if let Some(v) = continuation {
            s.deg().de(WireText::an(v)?);
        }
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 4)?;
        let body = Self {
            from: bank(s, 0)?,
            to: bank(s, 1)?,
            limit: scalar(s, 2)?.as_deref().map(number).transpose()?,
            continuation: scalar(s, 3)?,
        };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hikom4 {
    const REQUIRES_REFERENCE: bool = true;
}
impl SegmentPayload for Hikom4 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HIKOM";
    const VERSION: u16 = 4;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.validate()?;
        let Self {
            bank,
            language,
            access,
        } = self;
        write_bank(bank, s)?;
        s.deg().de(*language);
        for a in access {
            let mut g = s.deg();
            match a {
                Access::Https(v) => {
                    g.de(3u16).de(WireText::an(v)?);
                }
                Access::TOnline { address, suffix } => {
                    g.de(1u16)
                        .de(WireText::an(address)?)
                        .de(WireText::an(suffix)?);
                }
                Access::Tcp {
                    address,
                    filter,
                    version,
                } => {
                    g.de(2u16)
                        .de(WireText::an(address)?)
                        .de(b"".as_slice())
                        .de(filter.as_bytes());
                    if let Some(n) = version {
                        g.de(*n);
                    }
                }
            }
        }
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 11)?;
        let body = Self {
            bank: bank(s, 0)?.ok_or(MiscError::Field("bank"))?,
            language: num(s, 1)?,
            access: (2..11)
                .take_while(|i| s.deg(*i).is_some())
                .map(|i| access(s, i))
                .collect::<Result<_, _>>()?,
        };
        body.validate().map_err(field_error)?;
        Ok(body)
    }
}

impl NumberedPayload for Hikoms4 {
    const REQUIRES_REFERENCE: bool = true;
}
impl SegmentPayload for Hikoms4 {
    type DecodeError = MiscError;

    const TYPE: &'static str = "HIKOMS";
    const VERSION: u16 = 4;

    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.job.write(s);
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        layout::<Self>(s, 3)?;
        Ok(Self {
            job: JobParameters::read(s).map_err(|_| MiscError::Field("job parameters"))?,
        })
    }
}

/// Maps shared codec validation failures to administrative errors.
fn field_error(e: WriteError) -> MiscError {
    match e {
        WriteError::InvalidField(field) => MiscError::Field(field),
        WriteError::InvalidCharacter => MiscError::Field("character repertoire"),
        other => MiscError::Wire(other),
    }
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

impl Hksyn3 {
    /// Checks the synchronization mode in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        sync_mode::validate(self.mode)
    }
}

impl Hkend1 {
    /// Checks the dialog identifier in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        text(&self.id, 30, false)?;
        Ok(())
    }
}

impl Hikim2 {
    /// Checks announcement text in either codec direction.
    fn validate(&self) -> Result<(), WriteError> {
        text(&self.subject, 35, false)?;
        text(&self.text, 2048, true)?;
        Ok(())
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
