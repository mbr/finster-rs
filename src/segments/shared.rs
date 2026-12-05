//! Shared types used by multiple security segments.

use jiff::civil::DateTime;

use crate::wire::writer::{DegWriter, WriteDe, WriteDeg};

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

impl WriteDeg for SecurityProfile {
    fn write_deg(&self, deg: &mut DegWriter) {
        let (method, version): (&[u8], &[u8]) = match self {
            Self::PinTanOneStep => (b"PIN", b"1"),
            Self::PinTanTwoStep => (b"PIN", b"2"),
            Self::Unknown { method, version } => (method.as_bytes(), version.as_bytes()),
        };
        deg.de(method).de(version);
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

impl WriteDe for SecurityRole {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Iss => out.push(b'1'),
            Self::Con => out.push(b'2'),
            Self::Wit => out.push(b'3'),
            Self::Unknown(code) => out.push(*code),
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
}

impl WriteDeg for SecurityIdDetails {
    fn write_deg(&self, deg: &mut DegWriter) {
        deg.de(self.role);
        match &self.cid {
            Some(cid) => deg.de(cid.as_slice()),
            None => deg.de(""),
        };
        deg.de(&self.system_id);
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

impl WriteDe for DatetimeType {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Stz => out.push(b'1'),
            Self::Tos => out.push(b'6'),
            Self::Unknown(code) => out.push(*code),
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
}

impl WriteDeg for SecurityDatetime {
    fn write_deg(&self, deg: &mut DegWriter) {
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
        deg.de(self.datetime_type).de(&date_str).de(&time_str);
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

impl WriteDe for KeyType {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Signature => out.push(b'S'),
            Self::Encryption => out.push(b'V'),
            Self::Unknown(code) => out.push(*code),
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
}

impl WriteDeg for KeyName {
    fn write_deg(&self, deg: &mut DegWriter) {
        deg.de(&self.country)
            .de(&self.bank_code)
            .de(&self.user_id)
            .de(self.key_type)
            .de(self.key_num)
            .de(self.key_version);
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

impl WriteDe for SecurityFunction {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::OneStep => out.extend_from_slice(b"999"),
            Self::DummyEncryption => out.extend_from_slice(b"998"),
            Self::TanMethod(code) => out.extend_from_slice(code.as_bytes()),
            Self::Unknown(code) => out.extend_from_slice(code.as_bytes()),
        }
    }
}
