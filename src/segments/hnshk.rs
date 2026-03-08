//! Signature header segment (`HNSHK`).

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

/// Security application area.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityArea {
    /// Signature header and message (code "1").
    Shm,
    /// Signature header only (code "2").
    Shh,
    /// Unrecognized area from bank response.
    Unknown(u8),
}

impl SecurityArea {
    /// Returns the wire format code.
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Shm => b"1",
            Self::Shh => b"2",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Hash algorithm usage mode.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HashUsage {
    /// Owner hash (code "1").
    OwnerHash,
    /// Unrecognized usage from bank response.
    Unknown(u8),
}

impl HashUsage {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OwnerHash => b"1",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Hash algorithm identifier.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HashAlgorithmId {
    /// PIN/TAN dummy (code "999").
    PinTanDummy,
    /// Unrecognized algorithm from bank response.
    Unknown(u8),
}

impl HashAlgorithmId {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::PinTanDummy => b"999",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Dummy hash algorithm parameters for PIN/TAN mode.
#[derive(Clone, Debug, Eq, PartialEq)]
struct HashAlgorithm {
    /// Hash usage.
    usage: HashUsage,
    /// Hash algorithm identifier.
    algorithm: HashAlgorithmId,
    /// Algorithm parameter name.
    param: AlgorithmParamName,
}

impl Default for HashAlgorithm {
    fn default() -> Self {
        Self {
            usage: HashUsage::OwnerHash,
            algorithm: HashAlgorithmId::PinTanDummy,
            param: AlgorithmParamName::Standard,
        }
    }
}

impl HashAlgorithm {
    fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.usage.as_bytes().to_vec()),
            RawDe(self.algorithm.as_bytes().to_vec()),
            RawDe(self.param.as_bytes().to_vec()),
        ])
    }
}

/// Signature algorithm usage mode.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SignatureUsage {
    /// Owner signature (code "6").
    OwnerSignature,
    /// Unrecognized usage from bank response.
    Unknown(u8),
}

impl SignatureUsage {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OwnerSignature => b"6",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Signature algorithm identifier.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SignatureAlgorithmId {
    /// RSA (code "10").
    Rsa,
    /// Unrecognized algorithm from bank response.
    Unknown(u8),
}

impl SignatureAlgorithmId {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Rsa => b"10",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Signature operation mode.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SignatureMode {
    /// ISO 9796-1 (code "16").
    Iso9796,
    /// Unrecognized mode from bank response.
    Unknown(u8),
}

impl SignatureMode {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Iso9796 => b"16",
            Self::Unknown(code) => std::slice::from_ref(code),
        }
    }
}

/// Signature algorithm parameters for PIN/TAN mode.
#[derive(Clone, Debug, Eq, PartialEq)]
struct SignatureAlgorithm {
    /// Algorithm usage.
    usage: SignatureUsage,
    /// Algorithm identifier.
    algorithm: SignatureAlgorithmId,
    /// Operation mode.
    mode: SignatureMode,
}

impl Default for SignatureAlgorithm {
    fn default() -> Self {
        Self {
            usage: SignatureUsage::OwnerSignature,
            algorithm: SignatureAlgorithmId::Rsa,
            mode: SignatureMode::Iso9796,
        }
    }
}

impl SignatureAlgorithm {
    fn to_deg(&self) -> RawDeg {
        RawDeg(vec![
            RawDe(self.usage.as_bytes().to_vec()),
            RawDe(self.algorithm.as_bytes().to_vec()),
            RawDe(self.mode.as_bytes().to_vec()),
        ])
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

/// Signature header payload (`HNSHK` version 4).
///
/// Begins a signed block of segments. The `security_reference` must match the corresponding
/// `HNSHA` footer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnshk {
    /// Security profile.
    pub security_profile: SecurityProfile,
    /// Security function.
    pub security_function: SecurityFunction,
    /// Random reference that pairs with `HNSHA`.
    pub security_reference: String,
    /// Security application area.
    pub security_area: SecurityArea,
    /// Security role.
    pub security_role: SecurityRole,
    /// Sender identification.
    pub security_id_details: SecurityIdDetails,
    /// Signature reference number (increments per signature).
    pub security_ref_number: u32,
    /// Timestamp for signature.
    pub security_datetime: SecurityDatetime,
    /// Hash algorithm parameters (dummy for PIN/TAN).
    hash_algorithm: HashAlgorithm,
    /// Signature algorithm parameters (dummy for PIN/TAN).
    signature_algorithm: SignatureAlgorithm,
    /// Key identification.
    pub key_name: KeyName,
}

impl Hnshk {
    /// Creates a signature header for one-step PIN authentication.
    pub fn one_step<T, U, V, W>(
        seg_num: u16,
        security_reference: T,
        security_ref_number: u32,
        bank_code: U,
        user_id: V,
        system_id: W,
        datetime: jiff::civil::DateTime,
    ) -> Segment<Self>
    where
        T: Into<String>,
        U: Into<String>,
        V: Into<String>,
        W: Into<String>,
    {
        let bank_code = bank_code.into();
        let user_id = user_id.into();
        Segment::new(
            seg_num,
            Self {
                security_profile: SecurityProfile::PinTanOneStep,
                security_function: SecurityFunction::OneStep,
                security_reference: security_reference.into(),
                security_area: SecurityArea::Shm,
                security_role: SecurityRole::Iss,
                security_id_details: SecurityIdDetails::software(system_id),
                security_ref_number,
                security_datetime: SecurityDatetime::security_time(datetime),
                hash_algorithm: HashAlgorithm::default(),
                signature_algorithm: SignatureAlgorithm::default(),
                key_name: KeyName::signature(&bank_code, &user_id),
            },
        )
    }
}

impl SegmentPayload for Hnshk {
    const TYPE: &'static str = "HNSHK";
    const VERSION: u16 = 4;

    fn to_degs(&self) -> Vec<RawDeg> {
        vec![
            self.security_profile.to_deg(),
            RawDeg(vec![RawDe(self.security_function.as_bytes().to_vec())]),
            RawDeg(vec![RawDe(self.security_reference.as_bytes().to_vec())]),
            RawDeg(vec![RawDe(self.security_area.as_bytes().to_vec())]),
            RawDeg(vec![RawDe(self.security_role.as_bytes().to_vec())]),
            self.security_id_details.to_deg(),
            RawDeg(vec![RawDe(
                self.security_ref_number.to_string().into_bytes(),
            )]),
            self.security_datetime.to_deg(),
            self.hash_algorithm.to_deg(),
            self.signature_algorithm.to_deg(),
            self.key_name.to_deg(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::Hnshk;
    use crate::wire::parse_segments;

    #[test]
    fn serializes_to_wire_format() {
        let sig = Hnshk::one_step(
            2,
            "REF123",
            1,
            "12345678",
            "testuser",
            "0",
            date(2024, 3, 1).at(12, 0, 0, 0),
        );
        let mut buf = Vec::new();
        sig.write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNSHK:2:4+PIN:1+999+REF123+1+1+"));
    }

    #[test]
    fn round_trip() {
        let sig = Hnshk::one_step(
            2,
            "REF123",
            1,
            "12345678",
            "testuser",
            "0",
            date(2024, 3, 1).at(12, 0, 0, 0),
        );
        let mut buf = Vec::new();
        sig.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNSHK");
        assert_eq!(segments[0].0[3].0[0].0, b"REF123");
    }
}
