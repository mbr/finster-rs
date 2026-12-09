//! HBCI key management and certificate policy (B.6.1 and B.3.1.1.1.1).
//!
//! Supports German bank identifiers and the current RAH profiles. Key and
//! certificate data are opaque; this codec does not authenticate either.

use jiff::civil::{Date, Time};
use sec::Secret;

use super::SecurityError;
use crate::{field::job::JobParameters, segments::SegmentPayload, wire::writer::WireText};

mod key_serde;
pub mod policy;
mod policy_serde;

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
}
