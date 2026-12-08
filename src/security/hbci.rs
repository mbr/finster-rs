//! HBCI key management and certificate policy (B.6.1 and B.3.1.1.1.1).
//!
//! Supports German bank identifiers and the current RAH profiles. Key and
//! certificate data are opaque; this codec does not authenticate either.

use jiff::civil::{Date, Time};
use sec::Secret;

use super::{SecurityError, binary, groups, number, shape, text};
use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, WireText},
};

pub mod policy;

/// Represents a decoded HBCI administrative or parameter segment.
#[derive(Clone, Debug)]
pub enum Hbci {
    /// A public-key distribution or revocation operation.
    Key(KeyManagement),
    /// Bank certificate-processing requirements.
    Policy(policy::CertificatePolicy),
}

/// Dispatches a transmitted segment by identifier and version.
pub fn decode(s: &ParsedSegment) -> Result<Hbci, SecurityError> {
    match (s.seg_type(), s.version()) {
        ("HICERS", 1) => policy::decode(s).map(Hbci::Policy),
        _ => decode_key(s).map(Hbci::Key),
    }
}

impl Hbci {
    /// Writes the segment, including its original header metadata.
    pub fn write_to(&self, w: &mut MessageWriter<'_>) -> Result<(), SecurityError> {
        match self {
            Self::Key(k) => k.write_to(w),
            Self::Policy(p) => p.write_to(w),
        }
    }
}

/// Identifies a German bank's or customer's key.
#[derive(Clone, Debug)]
pub struct KeyName {
    /// Eight-digit German bank code.
    pub bank: String,
    /// Key owner identifier.
    pub owner: Secret<String>,
    /// Key type: S (authentication), D (signature), or V (encryption).
    pub kind: char,
    /// Key number.
    pub number: u16,
    /// Key version.
    pub version: u16,
}

/// Carries an RSA public key, preserving permitted leading zero bytes.
#[derive(Clone, Debug)]
pub struct PublicKey {
    /// Algorithm mode (2 or 18 for encryption, 19 for signing).
    pub mode: u16,
    /// Big-endian modulus.
    pub modulus: Secret<Vec<u8>>,
    /// Big-endian public exponent.
    pub exponent: Secret<Vec<u8>>,
}

/// Carries an opaque certificate accompanying a key-management operation.
#[derive(Clone, Debug)]
pub struct Certificate {
    /// Certificate format (1, 2, or 3).
    pub format: u16,
    /// Certificate contents.
    pub contents: Secret<Vec<u8>>,
}

/// Correlates a bank response with a customer's message.
#[derive(Clone, Debug)]
pub struct Reply {
    /// Dialog ID of the request.
    pub dialog: Secret<String>,
    /// Request message number.
    pub message: u16,
}

/// Represents a CRT timestamp, including the permitted type-only form.
#[derive(Clone, Debug, Default)]
pub struct RevocationTime {
    /// Local calendar date, if supplied.
    pub date: Option<Date>,
    /// Local time, only present with a date.
    pub time: Option<Time>,
}

/// Selects a version 3 key-management segment and its specific fields.
#[derive(Clone, Debug)]
pub enum Operation {
    /// Requests the institute's key (HKISA).
    Request {
        /// RAH profile version.
        profile: u16,
    },
    /// Announces a replacement customer key (HKSAK).
    Change {
        /// RAH profile version.
        profile: u16,
        /// New public key.
        key: PublicKey,
    },
    /// Returns the institute's key (HIISA).
    Deliver {
        /// Request correlation.
        reply: Reply,
        /// Institute key.
        key: PublicKey,
    },
    /// Revokes the customer's signing key (HKSSP).
    Revoke {
        /// RAH profile version.
        profile: u16,
        /// Reason code.
        reason: u16,
        /// Effective revocation timestamp.
        effective: Option<RevocationTime>,
    },
    /// Confirms revocation (HISSP).
    Confirm {
        /// Request correlation.
        reply: Reply,
        /// Reason code.
        reason: u16,
        /// Effective revocation timestamp.
        effective: RevocationTime,
    },
}

/// Holds a complete HBCI key-management segment.
#[derive(Clone, Debug)]
pub struct KeyManagement {
    /// Segment number within its message.
    pub number: u16,
    /// Required request-segment reference in a bank response; absent in requests.
    pub reference: Option<u16>,
    /// Key targeted by the operation.
    pub name: KeyName,
    /// Function and operation-specific data.
    pub operation: Operation,
    /// Optional certificate for the named key.
    pub certificate: Option<Certificate>,
}

/// Checks a schema condition without including field values in errors.
fn require(condition: bool, field: &'static str) -> Result<(), SecurityError> {
    condition.then_some(()).ok_or(SecurityError::Field(field))
}

/// Checks exact code spelling, without numeric coercion or text trimming.
fn literal(s: &ParsedSegment, g: usize, d: usize, value: &[u8]) -> Result<(), SecurityError> {
    require(!s.is_binary(g, d) && s.de(g, d) == Some(value), "HBCI code")
}

/// Reads one numeric element from its own group.
fn scalar(s: &ParsedSegment, g: usize, digits: usize) -> Result<u16, SecurityError> {
    shape(s, g, 1, 1)?;
    Ok(number(s, g, 0, digits)? as u16)
}

/// Reads an RSA key with fixed purpose and parameter identifiers.
fn public_key(s: &ParsedSegment, g: usize, kind: char) -> Result<PublicKey, SecurityError> {
    shape(s, g, 7, 7)?;
    literal(s, g, 0, if kind == 'V' { b"5" } else { b"6" })?;
    literal(s, g, 2, b"10")?;
    literal(s, g, 4, b"12")?;
    literal(s, g, 6, b"13")?;
    Ok(PublicKey {
        mode: number(s, g, 1, 2)? as u16,
        modulus: Secret::new(binary(s, g, 3, 512)?.to_vec()),
        exponent: Secret::new(binary(s, g, 5, 512)?.to_vec()),
    })
}

/// Reads the type and conditionally present civil date and time.
fn timestamp(s: &ParsedSegment, g: usize) -> Result<RevocationTime, SecurityError> {
    shape(s, g, 1, 3)?;
    literal(s, g, 0, b"6")?;
    let digits = |d, n| -> Result<Option<&str>, SecurityError> {
        let Some(v) = s.de(g, d) else { return Ok(None) };
        if v.is_empty() && !s.is_binary(g, d) {
            return Ok(None);
        }
        require(
            !s.is_binary(g, d) && v.len() == n && v.iter().all(u8::is_ascii_digit),
            "revocation timestamp",
        )?;
        Ok(Some(std::str::from_utf8(v).map_err(|_| {
            SecurityError::Field("revocation timestamp")
        })?))
    };
    let date = digits(1, 8)?
        .map(|v| format!("{}-{}-{}", &v[..4], &v[4..6], &v[6..]).parse::<Date>())
        .transpose()
        .map_err(|_| SecurityError::Field("revocation date"))?;
    let clock = digits(2, 6)?;
    require(clock.is_none_or(|v| &v[4..] < "60"), "revocation seconds")?;
    let time = clock
        .map(|v| format!("{}:{}:{}", &v[..2], &v[2..4], &v[4..]).parse::<Time>())
        .transpose()
        .map_err(|_| SecurityError::Field("revocation time"))?;
    Ok(RevocationTime { date, time })
}

/// Decodes one version 3 key-management segment from transmitted bytes.
fn decode_key(s: &ParsedSegment) -> Result<KeyManagement, SecurityError> {
    let (function, response, min, max) = match (s.seg_type(), s.version()) {
        ("HKISA", 3) => (124, false, 4, 5),
        ("HKSAK", 3) => (112, false, 5, 6),
        ("HKSSP", 3) => (130, false, 5, 7),
        ("HIISA", 3) => (224, true, 6, 7),
        ("HISSP", 3) => (231, true, 7, 8),
        _ => return Err(SecurityError::Unsupported),
    };
    groups(s, min, max)?;
    require(
        scalar(s, 0, 1)? == if response { 1 } else { 2 },
        "message relationship",
    )?;
    require(
        scalar(s, if response { 3 } else { 1 }, 3)? == function,
        "key management function",
    )?;
    let n = if response { 4 } else { 3 };
    shape(s, n, 6, 6)?;
    literal(s, n, 0, b"280")?;
    let name = KeyName {
        bank: text(s, n, 1, 8)?,
        owner: Secret::new(text(s, n, 2, 30)?),
        kind: match s.de(n, 3) {
            Some(b"S") => 'S',
            Some(b"D") => 'D',
            Some(b"V") => 'V',
            _ => return Err(SecurityError::Field("key type")),
        },
        number: number(s, n, 4, 3)? as u16,
        version: number(s, n, 5, 3)? as u16,
    };
    require(!s.is_binary(n, 3), "key type")?;
    let operation = if response {
        shape(s, 1, 1, 1)?;
        let reply = Reply {
            dialog: Secret::new(text(s, 1, 0, 30)?),
            message: scalar(s, 2, 4)?,
        };
        if function == 224 {
            Operation::Deliver {
                reply,
                key: public_key(s, 5, name.kind)?,
            }
        } else {
            Operation::Confirm {
                reply,
                reason: scalar(s, 5, 3)?,
                effective: timestamp(s, 6)?,
            }
        }
    } else {
        shape(s, 2, 2, 2)?;
        literal(s, 2, 0, b"RAH")?;
        let profile = number(s, 2, 1, 3)? as u16;
        match function {
            124 => Operation::Request { profile },
            112 => Operation::Change {
                profile,
                key: public_key(s, 4, name.kind)?,
            },
            _ => Operation::Revoke {
                profile,
                reason: scalar(s, 4, 3)?,
                effective: match s.de(5, 0) {
                    None => None,
                    Some(b"") => {
                        shape(s, 5, 1, 1)?;
                        literal(s, 5, 0, b"")?;
                        None
                    }
                    _ => Some(timestamp(s, 5)?),
                },
            },
        }
    };
    let certificate = if s.de(max - 1, 0) == Some(&[][..]) {
        shape(s, max - 1, 1, 1)?;
        literal(s, max - 1, 0, b"")?;
        None
    } else if s.deg(max - 1).is_some() {
        shape(s, max - 1, 2, 2)?;
        Some(Certificate {
            format: number(s, max - 1, 0, 1)? as u16,
            contents: Secret::new(binary(s, max - 1, 1, 4096)?.to_vec()),
        })
    } else {
        None
    };
    let value = KeyManagement {
        number: s.seg_num(),
        reference: s.reference(),
        name,
        operation,
        certificate,
    };
    value.validate()?;
    Ok(value)
}

/// Distinguishes the customer profile from the bank correlation fields.
enum Origin<'a> {
    /// A customer request using a RAH profile.
    Customer(u16),
    /// A bank response to a customer message.
    Bank(&'a Reply),
}

impl Operation {
    /// Returns the identifier and fixed function code.
    fn identity(&self) -> (&'static str, u16) {
        match self {
            Self::Request { .. } => ("HKISA", 124),
            Self::Change { .. } => ("HKSAK", 112),
            Self::Deliver { .. } => ("HIISA", 224),
            Self::Revoke { .. } => ("HKSSP", 130),
            Self::Confirm { .. } => ("HISSP", 231),
        }
    }
    /// Returns the customer profile, or the bank's correlation fields.
    fn origin(&self) -> Origin<'_> {
        match self {
            Self::Request { profile }
            | Self::Change { profile, .. }
            | Self::Revoke { profile, .. } => Origin::Customer(*profile),
            Self::Deliver { reply, .. } | Self::Confirm { reply, .. } => Origin::Bank(reply),
        }
    }
    /// Returns RSA material for an operation transporting a public key.
    fn key(&self) -> Option<&PublicKey> {
        match self {
            Self::Change { key, .. } | Self::Deliver { key, .. } => Some(key),
            _ => None,
        }
    }
    /// Returns revocation fields when applicable.
    fn revocation(&self) -> Option<(u16, Option<&RevocationTime>)> {
        match self {
            Self::Revoke {
                reason, effective, ..
            } => Some((*reason, effective.as_ref())),
            Self::Confirm {
                reason, effective, ..
            } => Some((*reason, Some(effective))),
            _ => None,
        }
    }
}

impl KeyManagement {
    /// Checks shared field limits and consistency before accepting or emitting a body.
    fn validate(&self) -> Result<(), SecurityError> {
        let n = &self.name;
        require(
            n.bank.len() == 8 && n.bank.bytes().all(|b| b.is_ascii_digit()),
            "bank code",
        )?;
        WireText::an_required(n.owner.reveal(), 30, "owner").map_err(SecurityError::Write)?;
        require(
            matches!(n.kind, 'S' | 'D' | 'V') && n.number <= 999 && n.version <= 999,
            "key name",
        )?;
        match self.operation.origin() {
            Origin::Customer(profile) => {
                require(self.reference.is_none(), "customer reference")?;
                require(
                    matches!(profile, 7 | 9 | 10) && (n.kind != 'D' || profile == 7),
                    "RAH profile",
                )?
            }
            Origin::Bank(reply) => {
                require(self.reference.is_some(), "bank reference")?;
                WireText::an_required(reply.dialog.reveal(), 30, "dialog ID")
                    .map_err(SecurityError::Write)?;
                require(
                    (1..=9999).contains(&reply.message),
                    "request message number",
                )?
            }
        }
        if let Some(key) = self.operation.key() {
            require(
                if n.kind == 'V' {
                    matches!(key.mode, 2 | 18)
                } else {
                    key.mode == 19
                },
                "RSA mode",
            )?;
            require(
                (1..=512).contains(&key.modulus.reveal().len()),
                "RSA modulus",
            )?;
            let e = key.exponent.reveal();
            require(
                e.len() <= 512
                    && e.iter()
                        .position(|&b| b != 0)
                        .is_some_and(|i| e[i..] == [1, 0, 1]),
                "RSA exponent",
            )?;
        }
        if let Some((reason, effective)) = self.operation.revocation() {
            require(
                n.kind == 'S' && matches!(reason, 1 | 501 | 999),
                "revocation",
            )?;
            if let Some(t) = effective {
                require(
                    t.date.is_none_or(|d| d.year() >= 0)
                        && t.time
                            .is_none_or(|time| t.date.is_some() && time.subsec_nanosecond() == 0),
                    "revocation timestamp",
                )?
            }
        }
        if let Some(cert) = &self.certificate {
            require(
                (1..=3).contains(&cert.format)
                    && (1..=4096).contains(&cert.contents.reveal().len()),
                "certificate",
            )?
        }
        Ok(())
    }

    /// Writes a validated segment, preserving its number and bank reference.
    pub fn write_to(&self, w: &mut MessageWriter<'_>) -> Result<(), SecurityError> {
        self.validate()?;
        let (kind, function) = self.operation.identity();
        let mut s = match self.reference {
            Some(r) => w.segment_with_reference(kind, self.number, 3, r),
            None => w.segment(kind, self.number, 3),
        }
        .map_err(SecurityError::Write)?;
        match self.operation.origin() {
            Origin::Customer(profile) => {
                s.deg().de(2u16);
                s.deg().de(function);
                s.deg().de(b"RAH".as_slice()).de(profile);
            }
            Origin::Bank(reply) => {
                s.deg().de(1u16);
                s.deg()
                    .de(WireText::an(reply.dialog.reveal()).map_err(SecurityError::Write)?);
                s.deg().de(reply.message);
                s.deg().de(function);
            }
        }
        let n = &self.name;
        s.deg()
            .de(b"280".as_slice())
            .de(n.bank.as_bytes())
            .de(WireText::an(n.owner.reveal()).map_err(SecurityError::Write)?)
            .de([n.kind as u8].as_slice())
            .de(n.number)
            .de(n.version);
        if let Some(k) = self.operation.key() {
            s.deg()
                .de(if n.kind == 'V' { 5u16 } else { 6 })
                .de(k.mode)
                .de(10u16)
                .de_binary(k.modulus.reveal())
                .de(12u16)
                .de_binary(k.exponent.reveal())
                .de(13u16);
        }
        if let Some((reason, effective)) = self.operation.revocation() {
            s.deg().de(reason);
            if let Some(t) = effective {
                let mut g = s.deg();
                g.de(6u16);
                if let Some(d) = t.date {
                    g.de(d.strftime("%Y%m%d").to_string().as_bytes());
                }
                if let Some(time) = t.time {
                    g.de(time.strftime("%H%M%S").to_string().as_bytes());
                }
            } else if self.certificate.is_some() {
                s.deg();
            }
        }
        if let Some(cert) = &self.certificate {
            s.deg().de(cert.format).de_binary(cert.contents.reveal());
        }
        Ok(())
    }
}
