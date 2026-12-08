//! Dialog administration and communication access (Formals C.3, C.4, C.8, I.5).

use thiserror::Error;

use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, SegmentWriter, WireText, WriteError},
};

/// Errors in administrative segment framing or payloads.
#[derive(Debug, Eq, Error, PartialEq)]
pub enum MiscError {
    /// No definition for this identifier and version.
    #[error("unsupported administrative segment")]
    Unsupported,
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

/// Institution identifier (`kik`, Messages B.2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bank {
    /// Three-digit country code, including leading zeroes.
    pub country: String,
    /// National identifier where the country has an identification system.
    pub code: Option<String>,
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

/// Version-specific segment body, independent of numbering and transport.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Misc {
    /// Customer identification (`HKIDN:2`).
    Identification {
        /// Requested institution.
        bank: Bank,
        /// Customer role identifier.
        customer: String,
        /// Customer system identifier.
        system: String,
        /// Whether a system ID is required.
        system_required: bool,
    },
    /// Processing preparation (`HKVVB:3`).
    Preparation {
        /// Cached bank parameter version.
        bpd: u16,
        /// Cached user parameter version.
        upd: u16,
        /// Requested dialog language; zero requests the bank default.
        language: u16,
        /// Registered product name.
        product: String,
        /// Product version.
        version: String,
    },
    /// Synchronization request (`HKSYN:3`), mode 0, 1 or 2.
    Synchronization(u16),
    /// End the named dialog (`HKEND:1`).
    DialogEnd(String),
    /// Bank announcement (`HIKIM:2`).
    BankMessage {
        /// Message subject.
        subject: String,
        /// Message body, preserving whitespace.
        text: String,
    },
    /// Request access details (`HKKOM:4`).
    CommunicationRequest {
        /// Inclusive lower institution bound.
        from: Option<Bank>,
        /// Inclusive upper institution bound.
        to: Option<Bank>,
        /// Maximum entries in the reply.
        limit: Option<u16>,
        /// Continuation value returned by the bank.
        continuation: Option<String>,
    },
    /// Bank access details (`HIKOM:4`).
    Communication {
        /// Institution serving the listed addresses.
        bank: Bank,
        /// Bank's standard language (1..=3).
        language: u16,
        /// Offered communication services, in transmitted order.
        access: Vec<Access>,
    },
    /// Communication request parameters (`HIKOMS:4`).
    CommunicationParameters {
        /// Maximum requests per message.
        maximum: u16,
        /// Minimum required signatures.
        signatures: u16,
        /// Required security class.
        security: u16,
    },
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
fn bank(s: &ParsedSegment, i: usize) -> Result<Option<Bank>, MiscError> {
    let mut fields = group(s, i, 2)?.into_iter();
    match (fields.next().flatten(), fields.next().flatten()) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(MiscError::Field("country")),
        (Some(country), code) => Ok(Some(Bank { country, code })),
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
fn text(value: &str, max: usize, multiline: bool) -> Result<WireText<'_>, MiscError> {
    if value.is_empty()
        || value.chars().count() > max
        || (!multiline && value.trim_matches(' ') != value)
    {
        return Err(MiscError::Field("text length or padding"));
    }
    if multiline {
        WireText::txt_untrimmed(value)
    } else {
        WireText::an(value)
    }
    .map_err(|_| MiscError::Field("character repertoire"))
}

impl Bank {
    /// Checks the country field and the domestic BLZ convention.
    fn validate(&self) -> Result<(), MiscError> {
        if self.country.len() != 3 || !self.country.bytes().all(|b| b.is_ascii_digit()) {
            return Err(MiscError::Field("country"));
        }
        if self.country == "280"
            && !self
                .code
                .as_ref()
                .is_some_and(|v| v.len() == 8 && v.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(MiscError::Field("BLZ"));
        }
        if let Some(code) = &self.code {
            text(code, 30, false)?;
        }
        Ok(())
    }
    /// Appends a checked institution group.
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), MiscError> {
        let mut g = s.deg();
        g.de(self.country.as_bytes());
        if let Some(code) = &self.code {
            g.de(text(code, 30, false)?);
        }
        Ok(())
    }
}

impl Misc {
    /// Decodes one known body and validates the version and reference policy.
    pub fn parse(s: &ParsedSegment) -> Result<Self, MiscError> {
        let required = |i| scalar(s, i)?.ok_or(MiscError::Field("required scalar"));
        let num = |i| number(&required(i)?);
        let institution = |i| bank(s, i)?.ok_or(MiscError::Field("bank"));
        let (body, max) = match (s.seg_type(), s.version()) {
            ("HKIDN", 2) => (
                Self::Identification {
                    bank: institution(0)?,
                    customer: required(1)?,
                    system: required(2)?,
                    system_required: match num(3)? {
                        0 => false,
                        1 => true,
                        _ => return Err(MiscError::Field("system status")),
                    },
                },
                4,
            ),
            ("HKVVB", 3) => (
                Self::Preparation {
                    bpd: num(0)?,
                    upd: num(1)?,
                    language: num(2)?,
                    product: required(3)?,
                    version: required(4)?,
                },
                5,
            ),
            ("HKSYN", 3) => (Self::Synchronization(num(0)?), 1),
            ("HKEND", 1) => (Self::DialogEnd(required(0)?), 1),
            ("HIKIM", 2) => (
                Self::BankMessage {
                    subject: required(0)?,
                    text: required(1)?,
                },
                2,
            ),
            ("HKKOM", 4) => (
                Self::CommunicationRequest {
                    from: bank(s, 0)?,
                    to: bank(s, 1)?,
                    limit: scalar(s, 2)?.as_deref().map(number).transpose()?,
                    continuation: scalar(s, 3)?,
                },
                4,
            ),
            ("HIKOM", 4) => (
                Self::Communication {
                    bank: institution(0)?,
                    language: num(1)?,
                    access: (2..11)
                        .take_while(|i| s.deg(*i).is_some())
                        .map(|i| access(s, i))
                        .collect::<Result<_, _>>()?,
                },
                11,
            ),
            ("HIKOMS", 4) => (
                Self::CommunicationParameters {
                    maximum: num(0)?,
                    signatures: num(1)?,
                    security: num(2)?,
                },
                3,
            ),
            _ => return Err(MiscError::Unsupported),
        };
        if s.deg(max).is_some() {
            return Err(MiscError::Layout);
        }
        body.validate(s.reference())?;
        Ok(body)
    }

    /// Checks constraints shared by both codec directions.
    fn validate(&self, reference: Option<u16>) -> Result<(), MiscError> {
        if reference.is_some()
            != matches!(
                self,
                Self::Communication { .. } | Self::CommunicationParameters { .. }
            )
        {
            return Err(MiscError::Reference);
        }
        match self {
            Self::Identification {
                bank,
                customer,
                system,
                ..
            } => {
                bank.validate()?;
                text(customer, 30, false)?;
                text(system, 30, false)?;
            }
            Self::Preparation {
                bpd,
                upd,
                language,
                product,
                version,
            } => {
                if *bpd > 999 || *upd > 999 || *language > 3 {
                    return Err(MiscError::Field("processing preparation"));
                }
                text(product, 25, false)?;
                text(version, 5, false)?;
            }
            Self::Synchronization(mode) => {
                if *mode > 2 {
                    return Err(MiscError::Field("synchronization mode"));
                }
            }
            Self::DialogEnd(id) => {
                text(id, 30, false)?;
            }
            Self::BankMessage {
                subject,
                text: body,
            } => {
                text(subject, 35, false)?;
                text(body, 2048, true)?;
            }
            Self::CommunicationRequest {
                from,
                to,
                limit,
                continuation,
            } => {
                for bank in [from, to].into_iter().flatten() {
                    bank.validate()?;
                }
                if let (Some(a), Some(b)) = (from, to)
                    && (a.country != b.country || a.code > b.code)
                {
                    return Err(MiscError::Field("institution range"));
                }
                if limit.is_some_and(|v| !(1..=9999).contains(&v)) {
                    return Err(MiscError::Field("entry limit"));
                }
                if let Some(v) = continuation {
                    text(v, 35, false)?;
                }
            }
            Self::Communication {
                bank,
                language,
                access,
            } => {
                bank.validate()?;
                if !(1..=3).contains(language) || !(1..=9).contains(&access.len()) {
                    return Err(MiscError::Field("communication access"));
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
                                return Err(MiscError::Field("filter"));
                            }
                            address
                        }
                    };
                    text(address, 512, false)?;
                }
            }
            Self::CommunicationParameters {
                maximum,
                signatures,
                security,
            } => {
                if *maximum > 999 || *signatures > 3 || *security > 4 {
                    return Err(MiscError::Field("communication request parameters"));
                }
            }
        }
        Ok(())
    }

    /// Appends a complete segment; failures leave the destination unchanged.
    pub fn write(
        &self,
        number: u16,
        reference: Option<u16>,
        out: &mut Vec<u8>,
    ) -> Result<(), MiscError> {
        self.validate(reference)?;
        let (kind, version) = match self {
            Self::Identification { .. } => ("HKIDN", 2),
            Self::Preparation { .. } => ("HKVVB", 3),
            Self::Synchronization(_) => ("HKSYN", 3),
            Self::DialogEnd(_) => ("HKEND", 1),
            Self::BankMessage { .. } => ("HIKIM", 2),
            Self::CommunicationRequest { .. } => ("HKKOM", 4),
            Self::Communication { .. } => ("HIKOM", 4),
            Self::CommunicationParameters { .. } => ("HIKOMS", 4),
        };
        let mut buf = Vec::new();
        let mut msg = MessageWriter::new(&mut buf);
        let mut s = match reference {
            Some(r) => msg.segment_with_reference(kind, number, version, r),
            None => msg.segment(kind, number, version),
        }
        .map_err(MiscError::Wire)?;
        match self {
            Self::Identification {
                bank,
                customer,
                system,
                system_required,
            } => {
                bank.write(&mut s)?;
                for v in [customer, system] {
                    s.deg().de(WireText::an(v).map_err(MiscError::Wire)?);
                }
                s.deg().de(u16::from(*system_required));
            }
            Self::Preparation {
                bpd,
                upd,
                language,
                product,
                version,
            } => {
                for n in [bpd, upd, language] {
                    s.deg().de(*n);
                }
                for v in [product, version] {
                    s.deg().de(WireText::an(v).map_err(MiscError::Wire)?);
                }
            }
            Self::Synchronization(n) => {
                s.deg().de(*n);
            }
            Self::DialogEnd(id) => {
                s.deg().de(WireText::an(id).map_err(MiscError::Wire)?);
            }
            Self::BankMessage { subject, text } => {
                s.deg().de(WireText::an(subject).map_err(MiscError::Wire)?);
                s.deg()
                    .de(WireText::txt_untrimmed(text).map_err(MiscError::Wire)?);
            }
            Self::CommunicationRequest {
                from,
                to,
                limit,
                continuation,
            } => {
                for (b, needed) in [
                    (
                        from,
                        to.is_some() || limit.is_some() || continuation.is_some(),
                    ),
                    (to, limit.is_some() || continuation.is_some()),
                ] {
                    if let Some(b) = b {
                        b.write(&mut s)?;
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
                    s.deg().de(WireText::an(v).map_err(MiscError::Wire)?);
                }
            }
            Self::Communication {
                bank,
                language,
                access,
            } => {
                bank.write(&mut s)?;
                s.deg().de(*language);
                for a in access {
                    let mut g = s.deg();
                    match a {
                        Access::Https(v) => {
                            g.de(3u16).de(WireText::an(v).map_err(MiscError::Wire)?);
                        }
                        Access::TOnline { address, suffix } => {
                            g.de(1u16)
                                .de(WireText::an(address).map_err(MiscError::Wire)?)
                                .de(WireText::an(suffix).map_err(MiscError::Wire)?);
                        }
                        Access::Tcp {
                            address,
                            filter,
                            version,
                        } => {
                            g.de(2u16)
                                .de(WireText::an(address).map_err(MiscError::Wire)?)
                                .de(b"".as_slice())
                                .de(filter.as_bytes());
                            if let Some(n) = version {
                                g.de(*n);
                            }
                        }
                    }
                }
            }
            Self::CommunicationParameters {
                maximum,
                signatures,
                security,
            } => {
                for n in [maximum, signatures, security] {
                    s.deg().de(*n);
                }
            }
        }
        drop(s);
        out.extend_from_slice(&buf);
        Ok(())
    }
}
