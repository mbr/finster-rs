//! Shared data element group (DEG) types used by multiple segments.
//!
//! These structures represent common DEGs that appear in security and envelope segments.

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
    /// Date in YYYYMMDD format.
    pub date: String,
    /// Time in HHMMSS format.
    pub time: String,
}

impl SecurityDatetime {
    /// Creates a security timestamp (`STZ` type).
    pub fn security_time<T: Into<String>, U: Into<String>>(date: T, time: U) -> Self {
        Self {
            datetime_type: DatetimeType::Stz,
            date: date.into(),
            time: time.into(),
        }
    }

    /// Serializes to a [`RawDeg`].
    pub fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.datetime_type.as_bytes().to_vec()),
            RawDe(self.date.as_bytes().to_vec()),
            RawDe(self.time.as_bytes().to_vec()),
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

/// User-provided authentication data (PIN and optional TAN).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserSignature {
    /// Personal identification number.
    pub pin: String,
    /// Transaction authentication number, if required.
    pub tan: Option<String>,
}

impl UserSignature {
    /// Creates a signature with PIN only (one-step authentication).
    pub fn pin_only<T: Into<String>>(pin: T) -> Self {
        Self {
            pin: pin.into(),
            tan: None,
        }
    }

    /// Creates a signature with both PIN and TAN (two-step authentication).
    pub fn with_tan<T: Into<String>, U: Into<String>>(pin: T, tan: U) -> Self {
        Self {
            pin: pin.into(),
            tan: Some(tan.into()),
        }
    }

    /// Serializes to a [`RawDeg`].
    pub fn to_deg(&self) -> RawDeg {
        let mut des = vec![RawDe(self.pin.as_bytes().to_vec())];
        if let Some(tan) = &self.tan {
            des.push(RawDe(tan.as_bytes().to_vec()));
        }
        RawDeg(des)
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyName, SecurityDatetime, SecurityIdDetails, SecurityProfile, UserSignature};
    use crate::wire::RawDe;

    #[test]
    fn security_profile_serializes() {
        let one_step = SecurityProfile::PinTanOneStep.to_deg();
        assert_eq!(one_step.0[0], RawDe(b"PIN".to_vec()));
        assert_eq!(one_step.0[1], RawDe(b"1".to_vec()));

        let two_step = SecurityProfile::PinTanTwoStep.to_deg();
        assert_eq!(two_step.0[1], RawDe(b"2".to_vec()));
    }

    #[test]
    fn security_id_details_serializes() {
        let details = SecurityIdDetails::software("0");
        let deg = details.to_deg();
        assert_eq!(deg.0.len(), 3);
        assert_eq!(deg.0[0], RawDe(b"1".to_vec()));
        assert_eq!(deg.0[1], RawDe(Vec::new()));
        assert_eq!(deg.0[2], RawDe(b"0".to_vec()));
    }

    #[test]
    fn security_datetime_serializes() {
        let dt = SecurityDatetime::security_time("20240301", "120000");
        let deg = dt.to_deg();
        assert_eq!(deg.0.len(), 3);
        assert_eq!(deg.0[0], RawDe(b"1".to_vec()));
        assert_eq!(deg.0[1], RawDe(b"20240301".to_vec()));
        assert_eq!(deg.0[2], RawDe(b"120000".to_vec()));
    }

    #[test]
    fn key_name_serializes() {
        let key = KeyName::signature("12345678", "testuser");
        let deg = key.to_deg();
        assert_eq!(deg.0.len(), 6);
        assert_eq!(deg.0[0], RawDe(b"280".to_vec()));
        assert_eq!(deg.0[1], RawDe(b"12345678".to_vec()));
        assert_eq!(deg.0[2], RawDe(b"testuser".to_vec()));
        assert_eq!(deg.0[3], RawDe(b"S".to_vec()));
    }

    #[test]
    fn user_signature_pin_only() {
        let sig = UserSignature::pin_only("secret");
        let deg = sig.to_deg();
        assert_eq!(deg.0.len(), 1);
        assert_eq!(deg.0[0], RawDe(b"secret".to_vec()));
    }

    #[test]
    fn user_signature_with_tan() {
        let sig = UserSignature::with_tan("secret", "123456");
        let deg = sig.to_deg();
        assert_eq!(deg.0.len(), 2);
        assert_eq!(deg.0[0], RawDe(b"secret".to_vec()));
        assert_eq!(deg.0[1], RawDe(b"123456".to_vec()));
    }
}
