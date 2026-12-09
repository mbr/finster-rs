//! HBCI key management and certificate policy (B.6.1 and B.3.1.1.1.1).
//!
//! Supports German bank identifiers and the current RAH profiles. Key and
//! certificate data are opaque; this codec does not authenticate either.

use jiff::civil::{Date, Time};
use sec::Secret;

use super::{SecurityError, binary, groups, number, shape, text};
use crate::{
    field::job::JobParameters,
    segments::{DecodePayload, SegmentPayload},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

pub mod policy;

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

/// Certificate-control parameters from the bank parameter data.
#[derive(Clone, Debug)]
pub struct Hicers1 {
    /// Common parameter limits.
    pub header: JobParameters,
    /// Overrides the business operation's security class.
    pub priority: bool,
    /// Requires client-side validation and use of bank certificates.
    pub processing_required: bool,
    /// Restricts certificate types, in D, S, V order.
    pub kinds: Option<[bool; 3]>,
    /// Restricts the policy to these procedures; empty means unrestricted.
    pub procedures: Vec<policy::Procedure>,
}

/// Requests the institute key.
#[derive(Clone, Debug)]
pub struct Hkisa3 {
    /// Key targeted by the operation.
    pub name: KeyName,
    /// RAH profile version.
    pub profile: u16,
    /// Optional certificate for the named key.
    pub certificate: Option<Certificate>,
}

/// Announces a replacement customer key.
#[derive(Clone, Debug)]
pub struct Hksak3 {
    /// Key targeted by the operation.
    pub name: KeyName,
    /// RAH profile version.
    pub profile: u16,
    /// RSA public key.
    pub key: PublicKey,
    /// Optional certificate for the named key.
    pub certificate: Option<Certificate>,
}

/// Delivers the institute key.
#[derive(Clone, Debug)]
pub struct Hiisa3 {
    /// Key targeted by the operation.
    pub name: KeyName,
    /// Request correlation.
    pub reply: Reply,
    /// RSA public key.
    pub key: PublicKey,
    /// Optional certificate for the named key.
    pub certificate: Option<Certificate>,
}

/// Revokes the customer signing key.
#[derive(Clone, Debug)]
pub struct Hkssp3 {
    /// Key targeted by the operation.
    pub name: KeyName,
    /// RAH profile version.
    pub profile: u16,
    /// Reason code.
    pub reason: u16,
    /// Effective revocation timestamp.
    pub effective: Option<RevocationTime>,
    /// Optional certificate for the named key.
    pub certificate: Option<Certificate>,
}

/// Confirms signing key revocation.
#[derive(Clone, Debug)]
pub struct Hissp3 {
    /// Key targeted by the operation.
    pub name: KeyName,
    /// Request correlation.
    pub reply: Reply,
    /// Reason code.
    pub reason: u16,
    /// Effective revocation timestamp.
    pub effective: RevocationTime,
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

/// Requires a request reference on responses only.
fn reference(s: &ParsedSegment, response: bool) -> Result<(), SecurityError> {
    require(s.reference().is_some() == response, "segment reference")
}

/// Reads the key name and verifies the fixed operation fields.
fn key_name(s: &ParsedSegment, response: bool, function: u16) -> Result<KeyName, SecurityError> {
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
    Ok(name)
}
/// Reads the request's RAH profile.
fn profile(s: &ParsedSegment) -> Result<u16, SecurityError> {
    shape(s, 2, 2, 2)?;
    literal(s, 2, 0, b"RAH")?;
    Ok(number(s, 2, 1, 3)? as u16)
}
/// Reads the reply correlation fields.
fn reply(s: &ParsedSegment) -> Result<Reply, SecurityError> {
    shape(s, 1, 1, 1)?;
    Ok(Reply {
        dialog: Secret::new(text(s, 1, 0, 30)?),
        message: scalar(s, 2, 4)?,
    })
}
/// Reads an optional revocation timestamp.
fn effective(s: &ParsedSegment) -> Result<Option<RevocationTime>, SecurityError> {
    Ok(match s.de(5, 0) {
        None => None,
        Some(b"") => {
            shape(s, 5, 1, 1)?;
            literal(s, 5, 0, b"")?;
            None
        }
        _ => Some(timestamp(s, 5)?),
    })
}
/// Reads the optional certificate group.
fn certificate(s: &ParsedSegment, g: usize) -> Result<Option<Certificate>, SecurityError> {
    Ok(if s.de(g, 0) == Some(&[][..]) {
        shape(s, g, 1, 1)?;
        literal(s, g, 0, b"")?;
        None
    } else if s.deg(g).is_some() {
        shape(s, g, 2, 2)?;
        Some(Certificate {
            format: number(s, g, 0, 1)? as u16,
            contents: Secret::new(binary(s, g, 1, 4096)?.to_vec()),
        })
    } else {
        None
    })
}
/// Distinguishes the customer profile from the bank correlation fields.
enum Origin<'a> {
    /// A customer request using a RAH profile.
    Customer(u16),
    /// A bank response to a customer message.
    Bank(&'a Reply),
}

/// Borrows the common body layout for validation and emission.
struct KeyBody<'a> {
    /// Key identifier.
    name: &'a KeyName,
    /// Transported certificate.
    certificate: Option<&'a Certificate>,
    /// Sender-specific fields.
    origin: Origin<'a>,
    /// Transported RSA key.
    key: Option<&'a PublicKey>,
    /// Revocation reason and timestamp.
    revocation: Option<(u16, Option<&'a RevocationTime>)>,
}
impl KeyBody<'_> {
    /// Checks shared field limits and consistency before accepting or emitting a body.
    fn validate(&self) -> Result<(), SecurityError> {
        let n = self.name;
        require(
            n.bank.len() == 8 && n.bank.bytes().all(|b| b.is_ascii_digit()),
            "bank code",
        )?;
        WireText::an_required(n.owner.reveal(), 30, "owner").map_err(SecurityError::Write)?;
        require(
            matches!(n.kind, 'S' | 'D' | 'V') && n.number <= 999 && n.version <= 999,
            "key name",
        )?;
        match self.origin {
            Origin::Customer(profile) => require(
                matches!(profile, 7 | 9 | 10) && (n.kind != 'D' || profile == 7),
                "RAH profile",
            )?,
            Origin::Bank(reply) => {
                WireText::an_required(reply.dialog.reveal(), 30, "dialog ID")
                    .map_err(SecurityError::Write)?;
                require(
                    (1..=9999).contains(&reply.message),
                    "request message number",
                )?
            }
        }
        if let Some(key) = self.key {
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
        if let Some((reason, effective)) = self.revocation {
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

    /// Emits the operation-specific fields in their shared wire order.
    fn write(&self, s: &mut SegmentWriter, function: u16) -> Result<(), WriteError> {
        self.validate()?;
        match self.origin {
            Origin::Customer(profile) => {
                s.deg().de(2u16);
                s.deg().de(function);
                s.deg().de(b"RAH".as_slice()).de(profile);
            }
            Origin::Bank(reply) => {
                s.deg().de(1u16);
                s.deg().de(WireText::an(reply.dialog.reveal())?);
                s.deg().de(reply.message);
                s.deg().de(function);
            }
        }
        let n = self.name;
        s.deg()
            .de(b"280".as_slice())
            .de(n.bank.as_bytes())
            .de(WireText::an(n.owner.reveal())?)
            .de([n.kind as u8].as_slice())
            .de(n.number)
            .de(n.version);
        if let Some(k) = self.key {
            s.deg()
                .de(if n.kind == 'V' { 5u16 } else { 6 })
                .de(k.mode)
                .de(10u16)
                .de_binary(k.modulus.reveal())
                .de(12u16)
                .de_binary(k.exponent.reveal())
                .de(13u16);
        }
        if let Some((reason, effective)) = self.revocation {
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
impl DecodePayload for Hkisa3 {
    type Error = SecurityError;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, false)?;
        groups(s, 4, 5)?;
        let name = key_name(s, false, 124)?;
        let value = Self {
            profile: profile(s)?,
            name,
            certificate: certificate(s, 4)?,
        };
        value.body().validate()?;
        Ok(value)
    }
}
impl Hkisa3 {
    /// Borrows the fields used by the shared wire layout.
    fn body(&self) -> KeyBody<'_> {
        KeyBody {
            name: &self.name,
            certificate: self.certificate.as_ref(),
            origin: Origin::Customer(self.profile),
            key: None,
            revocation: None,
        }
    }
}
impl SegmentPayload for Hkisa3 {
    const TYPE: &'static str = "HKISA";
    const VERSION: u16 = 3;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.body().write(s, 124)
    }
}
impl DecodePayload for Hksak3 {
    type Error = SecurityError;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, false)?;
        groups(s, 5, 6)?;
        let name = key_name(s, false, 112)?;
        let value = Self {
            profile: profile(s)?,
            key: public_key(s, 4, name.kind)?,
            name,
            certificate: certificate(s, 5)?,
        };
        value.body().validate()?;
        Ok(value)
    }
}
impl Hksak3 {
    /// Borrows the fields used by the shared wire layout.
    fn body(&self) -> KeyBody<'_> {
        KeyBody {
            name: &self.name,
            certificate: self.certificate.as_ref(),
            origin: Origin::Customer(self.profile),
            key: Some(&self.key),
            revocation: None,
        }
    }
}
impl SegmentPayload for Hksak3 {
    const TYPE: &'static str = "HKSAK";
    const VERSION: u16 = 3;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.body().write(s, 112)
    }
}
impl DecodePayload for Hiisa3 {
    type Error = SecurityError;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, true)?;
        groups(s, 6, 7)?;
        let name = key_name(s, true, 224)?;
        let value = Self {
            reply: reply(s)?,
            key: public_key(s, 5, name.kind)?,
            name,
            certificate: certificate(s, 6)?,
        };
        value.body().validate()?;
        Ok(value)
    }
}
impl Hiisa3 {
    /// Borrows the fields used by the shared wire layout.
    fn body(&self) -> KeyBody<'_> {
        KeyBody {
            name: &self.name,
            certificate: self.certificate.as_ref(),
            origin: Origin::Bank(&self.reply),
            key: Some(&self.key),
            revocation: None,
        }
    }
}
impl SegmentPayload for Hiisa3 {
    const TYPE: &'static str = "HIISA";
    const VERSION: u16 = 3;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.body().write(s, 224)
    }
}
impl DecodePayload for Hkssp3 {
    type Error = SecurityError;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, false)?;
        groups(s, 5, 7)?;
        let name = key_name(s, false, 130)?;
        let value = Self {
            profile: profile(s)?,
            reason: scalar(s, 4, 3)?,
            effective: effective(s)?,
            name,
            certificate: certificate(s, 6)?,
        };
        value.body().validate()?;
        Ok(value)
    }
}
impl Hkssp3 {
    /// Borrows the fields used by the shared wire layout.
    fn body(&self) -> KeyBody<'_> {
        KeyBody {
            name: &self.name,
            certificate: self.certificate.as_ref(),
            origin: Origin::Customer(self.profile),
            key: None,
            revocation: Some((self.reason, self.effective.as_ref())),
        }
    }
}
impl SegmentPayload for Hkssp3 {
    const TYPE: &'static str = "HKSSP";
    const VERSION: u16 = 3;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.body().write(s, 130)
    }
}
impl DecodePayload for Hissp3 {
    type Error = SecurityError;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, true)?;
        groups(s, 7, 8)?;
        let name = key_name(s, true, 231)?;
        let value = Self {
            reply: reply(s)?,
            reason: scalar(s, 5, 3)?,
            effective: timestamp(s, 6)?,
            name,
            certificate: certificate(s, 7)?,
        };
        value.body().validate()?;
        Ok(value)
    }
}
impl Hissp3 {
    /// Borrows the fields used by the shared wire layout.
    fn body(&self) -> KeyBody<'_> {
        KeyBody {
            name: &self.name,
            certificate: self.certificate.as_ref(),
            origin: Origin::Bank(&self.reply),
            key: None,
            revocation: Some((self.reason, Some(&self.effective))),
        }
    }
}
impl SegmentPayload for Hissp3 {
    const TYPE: &'static str = "HISSP";
    const VERSION: u16 = 3;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.body().write(s, 231)
    }
}
