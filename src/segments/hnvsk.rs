//! Encryption header segment (`HNVSK`).

use crate::{
    segments::{
        Segment, SegmentPayload,
        shared::{
            KeyName, SecurityDatetime, SecurityFunction, SecurityIdDetails, SecurityProfile,
            SecurityRole,
        },
    },
    wire::{RawDe, RawDeg},
};

/// Compression function for message data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompressionFunction {
    /// No compression (code "0").
    None,
    /// Unrecognized compression from bank response.
    Unknown(u8),
}

impl CompressionFunction {
    /// Returns the wire format code.
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::None => b"0",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Encryption algorithm usage mode.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncryptionUsage {
    /// Owner symmetric (code "2").
    OwnerSymmetric,
    /// Unrecognized usage from bank response.
    Unknown(u8),
}

impl EncryptionUsage {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OwnerSymmetric => b"2",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Encryption operation mode.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncryptionMode {
    /// CBC mode (code "2").
    Cbc,
    /// Unrecognized mode from bank response.
    Unknown(u8),
}

impl EncryptionMode {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Cbc => b"2",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Encryption algorithm identifier.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncryptionAlgorithmId {
    /// 2-Key-Triple-DES, used as dummy for PIN/TAN (code "13").
    TwoKeyTripleDes,
    /// Unrecognized algorithm from bank response.
    Unknown(u8),
}

impl EncryptionAlgorithmId {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::TwoKeyTripleDes => b"13",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Key derivation method.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum KeyDerivation {
    /// No derivation (code "5").
    None,
    /// Unrecognized derivation from bank response.
    Unknown(u8),
}

impl KeyDerivation {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::None => b"5",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Algorithm parameter type.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AlgorithmParamType {
    /// Initialization vector (code "1").
    Iv,
    /// Unrecognized type from bank response.
    Unknown(u8),
}

impl AlgorithmParamType {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Iv => b"1",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Algorithm parameter name.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AlgorithmParamName {
    /// Standard (code "1").
    Standard,
    /// Unrecognized name from bank response.
    Unknown(u8),
}

impl AlgorithmParamName {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Standard => b"1",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Dummy encryption algorithm parameters for PIN/TAN mode.
///
/// These values indicate no actual encryption is performed (security via TLS transport).
#[derive(Clone, Debug, Eq, PartialEq)]
struct EncryptionAlgorithm {
    /// Algorithm usage.
    usage: EncryptionUsage,
    /// Operation mode.
    mode: EncryptionMode,
    /// Algorithm identifier.
    algorithm: EncryptionAlgorithmId,
    /// Initialization vector (8 bytes, all zeros for dummy).
    iv: Vec<u8>,
    /// Key derivation method.
    key_derivation: KeyDerivation,
    /// Algorithm parameter type.
    param_type: AlgorithmParamType,
    /// Algorithm parameter name.
    param_name: AlgorithmParamName,
}

impl Default for EncryptionAlgorithm {
    fn default() -> Self {
        Self {
            usage: EncryptionUsage::OwnerSymmetric,
            mode: EncryptionMode::Cbc,
            algorithm: EncryptionAlgorithmId::TwoKeyTripleDes,
            iv: vec![0; 8],
            key_derivation: KeyDerivation::None,
            param_type: AlgorithmParamType::Iv,
            param_name: AlgorithmParamName::Standard,
        }
    }
}

impl EncryptionAlgorithm {
    fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.usage.as_bytes().to_vec()),
            RawDe(self.mode.as_bytes().to_vec()),
            RawDe(self.algorithm.as_bytes().to_vec()),
            RawDe(self.iv.clone()),
            RawDe(self.key_derivation.as_bytes().to_vec()),
            RawDe(self.param_type.as_bytes().to_vec()),
            RawDe(self.param_name.as_bytes().to_vec()),
        ])
    }
}

/// Encryption header payload (`HNVSK` version 3).
///
/// Wraps the "encrypted" portion of the message. For PIN/TAN, no actual encryption occurs;
/// this segment uses dummy algorithm parameters since transport security is provided by TLS.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnvsk {
    /// Security profile.
    pub security_profile: SecurityProfile,
    /// Security function.
    pub security_function: SecurityFunction,
    /// Security role.
    pub security_role: SecurityRole,
    /// Sender identification.
    pub security_id_details: SecurityIdDetails,
    /// Timestamp for security operation.
    pub security_datetime: SecurityDatetime,
    /// Encryption algorithm parameters (dummy values).
    encryption_algorithm: EncryptionAlgorithm,
    /// Key identification.
    pub key_name: KeyName,
    /// Compression function.
    pub compression_function: CompressionFunction,
}

impl Hnvsk {
    /// Creates an encryption header for PIN/TAN one-step authentication as segment 998.
    pub fn pin_tan<T, U, V>(
        bank_code: T,
        user_id: U,
        system_id: V,
        datetime: jiff::civil::DateTime,
    ) -> Segment<Self>
    where
        T: Into<String>,
        U: Into<String>,
        V: Into<String>,
    {
        let bank_code = bank_code.into();
        let user_id = user_id.into();
        Segment::new(
            998,
            Self {
                security_profile: SecurityProfile::PinTanOneStep,
                security_function: SecurityFunction::DummyEncryption,
                security_role: SecurityRole::Iss,
                security_id_details: SecurityIdDetails::software(system_id),
                security_datetime: SecurityDatetime::security_time(datetime),
                encryption_algorithm: EncryptionAlgorithm::default(),
                key_name: KeyName::encryption(&bank_code, &user_id),
                compression_function: CompressionFunction::None,
            },
        )
    }
}

impl SegmentPayload for Hnvsk {
    const TYPE: &'static str = "HNVSK";
    const VERSION: u16 = 3;

    fn to_degs(&self) -> Vec<RawDeg> {
        vec![
            self.security_profile.to_deg(),
            RawDeg(vec![RawDe(self.security_function.as_bytes().to_vec())]),
            RawDeg(vec![RawDe(self.security_role.as_bytes().to_vec())]),
            self.security_id_details.to_deg(),
            self.security_datetime.to_deg(),
            self.encryption_algorithm.to_deg(),
            self.key_name.to_deg(),
            RawDeg(vec![RawDe(self.compression_function.as_bytes().to_vec())]),
        ]
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::Hnvsk;
    use crate::wire::parse_segments;

    #[test]
    fn serializes_to_wire_format() {
        let enc = Hnvsk::pin_tan(
            "12345678",
            "testuser",
            "0",
            date(2024, 3, 1).at(12, 0, 0, 0),
        );
        let mut buf = Vec::new();
        enc.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNVSK:998:3+PIN:1+998+1+"));
        assert!(wire.contains(":12345678:testuser:"));
    }

    #[test]
    fn round_trip() {
        let enc = Hnvsk::pin_tan(
            "12345678",
            "testuser",
            "0",
            date(2024, 3, 1).at(12, 0, 0, 0),
        );
        let mut buf = Vec::new();
        enc.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNVSK");
        assert_eq!(segments[0].0[1].0[0].0, b"PIN");
        assert_eq!(segments[0].0[1].0[1].0, b"1");
    }
}
