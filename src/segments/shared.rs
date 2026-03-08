//! Shared types used by multiple security segments.

use jiff::civil::DateTime;

use crate::wire::{RawDe, RawDeg};

/// Security profile for PIN/TAN authentication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityProfile {
    /// One-step authentication (PIN only, no TAN for read operations).
    PinTanOneStep,
    /// Two-step authentication (PIN + TAN).
    PinTanTwoStep,
    /// Unrecognized security profile from bank response.
    Unknown {
        /// Security method identifier.
        method: String,
        /// Method version (functions as a variant selector, e.g., "1" for one-step, "2" for two-step).
        version: String,
    },
}

impl SecurityProfile {
    /// Serializes to a [`RawDeg`].
    pub fn to_deg(&self) -> RawDeg {
        let (method, version): (&[u8], &[u8]) = match self {
            Self::PinTanOneStep => (b"PIN", b"1"),
            Self::PinTanTwoStep => (b"PIN", b"2"),
            Self::Unknown { method, version } => (method.as_bytes(), version.as_bytes()),
        };
        RawDeg(vec![RawDe(method.to_vec()), RawDe(version.to_vec())])
    }
}

/// Security party role in the authentication process.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityRole {
    /// Issuer of the security information (code "1").
    Iss,
    /// Consigner (code "2").
    Con,
    /// Witness (code "3").
    Wit,
    /// Unrecognized role from bank response.
    Unknown(u8),
}

impl SecurityRole {
    /// Returns the wire format code for this role.
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Iss => b"1",
            Self::Con => b"2",
            Self::Wit => b"3",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Identifies the party responsible for a security operation (signing or encryption).
///
/// Used in `HNVSK` and `HNSHK` segments to identify who created the signature or encryption. For
/// software clients using PIN/TAN, this typically contains the `ISS` role, no CID, and either
/// `"0"` (first connection) or a bank-assigned system ID (subsequent connections).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityIdDetails {
    /// Party's role in the security operation.
    pub role: SecurityRole,
    /// Card identification for chipcard-based auth, empty for software clients.
    pub cid: Option<Vec<u8>>,
    /// Persistent system identifier. Use "0" on first connection; the bank assigns an ID to
    /// reuse in future sessions.
    pub system_id: String,
}

impl SecurityIdDetails {
    /// Creates identification details for a software client with `ISS` (issuer) role.
    pub fn software<T: Into<String>>(system_id: T) -> Self {
        Self {
            role: SecurityRole::Iss,
            cid: None,
            system_id: system_id.into(),
        }
    }

    /// Serializes to a [`RawDeg`].
    pub fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.role.as_bytes().to_vec()),
            match &self.cid {
                Some(cid) => RawDe(cid.clone()),
                None => RawDe(Vec::new()),
            },
            RawDe(self.system_id.as_bytes().to_vec()),
        ])
    }
}

/// Type of security timestamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DatetimeType {
    /// Security timestamp (code "1").
    Stz,
    /// Time of signature (code "6").
    Tos,
    /// Unrecognized type from bank response.
    Unknown(u8),
}

impl DatetimeType {
    /// Returns the wire format code for this type.
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Stz => b"1",
            Self::Tos => b"6",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Security timestamp for message signing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityDatetime {
    /// Timestamp type.
    pub datetime_type: DatetimeType,
    /// Date and time of the security operation.
    pub datetime: DateTime,
}

impl SecurityDatetime {
    /// Creates a security timestamp (`STZ` type).
    pub fn security_time(datetime: DateTime) -> Self {
        Self {
            datetime_type: DatetimeType::Stz,
            datetime,
        }
    }

    /// Serializes to a [`RawDeg`].
    pub fn to_deg(&self) -> RawDeg {
        let date_str = format!(
            "{:04}{:02}{:02}",
            self.datetime.year(),
            self.datetime.month(),
            self.datetime.day()
        );
        let time_str = format!(
            "{:02}{:02}{:02}",
            self.datetime.hour(),
            self.datetime.minute(),
            self.datetime.second()
        );
        RawDeg(vec![
            RawDe(self.datetime_type.as_bytes().to_vec()),
            RawDe(date_str.into_bytes()),
            RawDe(time_str.into_bytes()),
        ])
    }
}

/// Type of cryptographic key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyType {
    /// Signature key (code "S").
    Signature,
    /// Encryption key (code "V").
    Encryption,
    /// Unrecognized key type from bank response.
    Unknown(u8),
}

impl KeyType {
    /// Returns the wire format code for this key type.
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Signature => b"S",
            Self::Encryption => b"V",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Key name identifying bank, user, and key for cryptographic operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyName {
    /// Country code (280 for Germany).
    pub country: String,
    /// Bank code (BLZ).
    pub bank_code: String,
    /// User identifier.
    pub user_id: String,
    /// Key type.
    pub key_type: KeyType,
    /// Key number.
    pub key_num: u16,
    /// Key version.
    pub key_version: u16,
}

impl KeyName {
    /// Creates a signature key name for German banks.
    pub fn signature<T: Into<String>, U: Into<String>>(bank_code: T, user_id: U) -> Self {
        Self {
            country: "280".to_owned(),
            bank_code: bank_code.into(),
            user_id: user_id.into(),
            key_type: KeyType::Signature,
            key_num: 0,
            key_version: 0,
        }
    }

    /// Creates an encryption key name for German banks.
    pub fn encryption<T: Into<String>, U: Into<String>>(bank_code: T, user_id: U) -> Self {
        Self {
            country: "280".to_owned(),
            bank_code: bank_code.into(),
            user_id: user_id.into(),
            key_type: KeyType::Encryption,
            key_num: 0,
            key_version: 0,
        }
    }

    /// Serializes to a [`RawDeg`].
    pub fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.country.as_bytes().to_vec()),
            RawDe(self.bank_code.as_bytes().to_vec()),
            RawDe(self.user_id.as_bytes().to_vec()),
            RawDe(self.key_type.as_bytes().to_vec()),
            RawDe(self.key_num.to_string().into_bytes()),
            RawDe(self.key_version.to_string().into_bytes()),
        ])
    }
}

/// Security function code for encryption or signature operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityFunction {
    /// One-step PIN authentication (code "999").
    OneStep,
    /// Dummy encryption function (code "998").
    DummyEncryption,
    /// Two-step TAN method with bank-specific code.
    TanMethod(String),
    /// Unrecognized function from bank response.
    Unknown(String),
}

impl SecurityFunction {
    /// Returns the wire format code.
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OneStep => b"999",
            Self::DummyEncryption => b"998",
            Self::TanMethod(code) => code.as_bytes(),
            Self::Unknown(code) => code.as_bytes(),
        }
    }
}
