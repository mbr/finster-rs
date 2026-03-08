//! Shared data element group types used by multiple segments.
//!
//! These structures represent common DEGs that appear in security and envelope segments.

use crate::wire::{RawDe, RawDeg};

/// Security profile specifying authentication method and version.
///
/// For PIN/TAN, use `PIN:1` (one-step) or `PIN:2` (two-step).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityProfile {
    /// Security method identifier (e.g., "PIN").
    pub method: String,
    /// Version of the security method.
    pub version: u16,
}

impl SecurityProfile {
    /// Creates a PIN/TAN profile with the given version.
    pub fn pin(version: u16) -> Self {
        Self {
            method: "PIN".to_owned(),
            version,
        }
    }

    /// Serializes to a raw DEG.
    pub fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.method.as_bytes().to_vec()),
            RawDe(self.version.to_string().into_bytes()),
        ])
    }
}

/// Security identification details for message sender.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityIdDetails {
    /// Security party role (typically "1" for message sender, "2" for message receiver).
    pub role: String,
    /// Card identification (CID), empty for software-based authentication.
    pub cid: Option<Vec<u8>>,
    /// System identifier assigned by the bank.
    pub system_id: String,
}

impl SecurityIdDetails {
    /// Creates identification details for a software client.
    pub fn software(system_id: impl Into<String>) -> Self {
        Self {
            role: "1".to_owned(),
            cid: None,
            system_id: system_id.into(),
        }
    }

    /// Serializes to a raw DEG.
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

/// Security timestamp for message signing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityDatetime {
    /// Timestamp type ("1" = security timestamp, "6" = time of signature).
    pub datetime_type: String,
    /// Date in YYYYMMDD format.
    pub date: String,
    /// Time in HHMMSS format.
    pub time: String,
}

impl SecurityDatetime {
    /// Creates a security timestamp (type "1").
    pub fn security_time(date: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            datetime_type: "1".to_owned(),
            date: date.into(),
            time: time.into(),
        }
    }

    /// Serializes to a raw DEG.
    pub fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.datetime_type.as_bytes().to_vec()),
            RawDe(self.date.as_bytes().to_vec()),
            RawDe(self.time.as_bytes().to_vec()),
        ])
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
    /// Key type ("S" for signature, "V" for encryption).
    pub key_type: String,
    /// Key number.
    pub key_num: u16,
    /// Key version.
    pub key_version: u16,
}

impl KeyName {
    /// Creates a signature key name for German banks.
    pub fn signature(bank_code: impl Into<String>, user_id: impl Into<String>) -> Self {
        Self {
            country: "280".to_owned(),
            bank_code: bank_code.into(),
            user_id: user_id.into(),
            key_type: "S".to_owned(),
            key_num: 0,
            key_version: 0,
        }
    }

    /// Creates an encryption key name for German banks.
    pub fn encryption(bank_code: impl Into<String>, user_id: impl Into<String>) -> Self {
        Self {
            country: "280".to_owned(),
            bank_code: bank_code.into(),
            user_id: user_id.into(),
            key_type: "V".to_owned(),
            key_num: 0,
            key_version: 0,
        }
    }

    /// Serializes to a raw DEG.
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
    pub fn pin_only(pin: impl Into<String>) -> Self {
        Self {
            pin: pin.into(),
            tan: None,
        }
    }

    /// Creates a signature with both PIN and TAN (two-step authentication).
    pub fn with_tan(pin: impl Into<String>, tan: impl Into<String>) -> Self {
        Self {
            pin: pin.into(),
            tan: Some(tan.into()),
        }
    }

    /// Serializes to a raw DEG.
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
        let profile = SecurityProfile::pin(1);
        let deg = profile.to_deg();
        assert_eq!(deg.0.len(), 2);
        assert_eq!(deg.0[0], RawDe(b"PIN".to_vec()));
        assert_eq!(deg.0[1], RawDe(b"1".to_vec()));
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
