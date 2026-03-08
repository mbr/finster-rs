//! Security segments for PIN/TAN authentication (`HNVSK`, `HNVSD`, `HNSHK`, `HNSHA`).
//!
//! FinTS uses a layered security model where messages are wrapped in encryption
//! (`HNVSK`/`HNVSD`) and signature (`HNSHK`/`HNSHA`) segments. For PIN/TAN over HTTPS, the
//! encryption is nominal (dummy values) since transport security is provided by TLS.

use super::deg::{
    KeyName, SecurityDatetime, SecurityIdDetails, SecurityProfile, SecurityRole, UserSignature,
};
use crate::wire::{RawDe, RawDeg, RawSegment};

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
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OneStep => b"999",
            Self::DummyEncryption => b"998",
            Self::TanMethod(code) => code.as_bytes(),
            Self::Unknown(code) => code.as_bytes(),
        }
    }
}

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

/// Segment type identifier for encryption header.
pub const HNVSK_TYPE: &str = "HNVSK";

/// Segment version for `HNVSK`.
pub const HNVSK_VERSION: u16 = 3;

/// Segment type identifier for encrypted data.
pub const HNVSD_TYPE: &str = "HNVSD";

/// Segment version for `HNVSD`.
pub const HNVSD_VERSION: u16 = 1;

/// Segment type identifier for signature header.
pub const HNSHK_TYPE: &str = "HNSHK";

/// Segment version for `HNSHK`.
pub const HNSHK_VERSION: u16 = 4;

/// Segment type identifier for signature footer.
pub const HNSHA_TYPE: &str = "HNSHA";

/// Segment version for `HNSHA`.
pub const HNSHA_VERSION: u16 = 2;

/// Encryption algorithm usage mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncryptionUsage {
    /// Owner symmetric (code "2").
    OwnerSymmetric,
}

impl EncryptionUsage {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OwnerSymmetric => b"2",
        }
    }
}

/// Encryption operation mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncryptionMode {
    /// CBC mode (code "2").
    Cbc,
}

impl EncryptionMode {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Cbc => b"2",
        }
    }
}

/// Encryption algorithm identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncryptionAlgorithmId {
    /// 2-Key-Triple-DES, used as dummy for PIN/TAN (code "13").
    TwoKeyTripleDes,
}

impl EncryptionAlgorithmId {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::TwoKeyTripleDes => b"13",
        }
    }
}

/// Key derivation method.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum KeyDerivation {
    /// No derivation (code "5").
    None,
}

impl KeyDerivation {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::None => b"5",
        }
    }
}

/// Algorithm parameter type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AlgorithmParamType {
    /// Initialization vector (code "1").
    Iv,
}

impl AlgorithmParamType {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Iv => b"1",
        }
    }
}

/// Algorithm parameter name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AlgorithmParamName {
    /// Standard (code "1").
    Standard,
}

impl AlgorithmParamName {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Standard => b"1",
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

/// Hash algorithm usage mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HashUsage {
    /// Owner hash (code "1").
    OwnerHash,
}

impl HashUsage {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OwnerHash => b"1",
        }
    }
}

/// Hash algorithm identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HashAlgorithmId {
    /// PIN/TAN dummy (code "999").
    PinTanDummy,
}

impl HashAlgorithmId {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::PinTanDummy => b"999",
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SignatureUsage {
    /// Owner signature (code "6").
    OwnerSignature,
}

impl SignatureUsage {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::OwnerSignature => b"6",
        }
    }
}

/// Signature algorithm identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SignatureAlgorithmId {
    /// RSA (code "10").
    Rsa,
}

impl SignatureAlgorithmId {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Rsa => b"10",
        }
    }
}

/// Signature operation mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SignatureMode {
    /// ISO 9796-1 (code "16").
    Iso9796,
}

impl SignatureMode {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Iso9796 => b"16",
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

/// Encryption header segment (`HNVSK` version 3).
///
/// Wraps the "encrypted" portion of the message. For PIN/TAN, no actual encryption occurs;
/// this segment uses dummy algorithm parameters since transport security is provided by TLS.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnvsk {
    /// Segment number (typically 998).
    pub seg_num: u16,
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
    /// Creates an encryption header for PIN/TAN one-step authentication.
    pub fn pin_tan<T, U, V, W, X>(bank_code: T, user_id: U, system_id: V, date: W, time: X) -> Self
    where
        T: Into<String>,
        U: Into<String>,
        V: Into<String>,
        W: Into<String>,
        X: Into<String>,
    {
        let bank_code = bank_code.into();
        let user_id = user_id.into();
        Self {
            seg_num: 998,
            security_profile: SecurityProfile::PinTanOneStep,
            security_function: SecurityFunction::DummyEncryption,
            security_role: SecurityRole::Iss,
            security_id_details: SecurityIdDetails::software(system_id),
            security_datetime: SecurityDatetime::security_time(date, time),
            encryption_algorithm: EncryptionAlgorithm::default(),
            key_name: KeyName::encryption(&bank_code, &user_id),
            compression_function: CompressionFunction::None,
        }
    }

    /// Serializes to a raw segment.
    pub fn to_raw(&self) -> RawSegment {
        RawSegment(vec![
            RawDeg(vec![
                RawDe(HNVSK_TYPE.as_bytes().to_vec()),
                RawDe(self.seg_num.to_string().into_bytes()),
                RawDe(HNVSK_VERSION.to_string().into_bytes()),
            ]),
            self.security_profile.to_deg(),
            RawDeg(vec![RawDe(self.security_function.as_bytes().to_vec())]),
            RawDeg(vec![RawDe(self.security_role.as_bytes().to_vec())]),
            self.security_id_details.to_deg(),
            self.security_datetime.to_deg(),
            self.encryption_algorithm.to_deg(),
            self.key_name.to_deg(),
            RawDeg(vec![RawDe(self.compression_function.as_bytes().to_vec())]),
        ])
    }
}

/// Encrypted data container segment (`HNVSD` version 1).
///
/// Contains the serialized inner segments as binary data. Uses special binary format (`@NNN@`)
/// rather than escaped text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnvsd {
    /// Segment number (typically 999).
    pub seg_num: u16,
    /// Serialized inner segments.
    inner_data: Vec<u8>,
}

impl Hnvsd {
    /// Creates an encrypted data container with the given inner segments.
    pub fn new(seg_num: u16, inner_data: Vec<u8>) -> Self {
        Self {
            seg_num,
            inner_data,
        }
    }

    /// Returns the inner data bytes.
    pub fn inner_data(&self) -> &[u8] {
        &self.inner_data
    }

    /// Writes the segment to the output buffer using binary format for inner data.
    ///
    /// Unlike other segments that use `to_raw().write()`, `HNVSD` must use binary format
    /// (`@NNN@data`) for the inner segments to preserve delimiters without escaping.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(HNVSD_TYPE.as_bytes());
        out.push(b':');
        out.extend_from_slice(self.seg_num.to_string().as_bytes());
        out.push(b':');
        out.extend_from_slice(HNVSD_VERSION.to_string().as_bytes());
        out.push(b'+');

        out.push(b'@');
        out.extend_from_slice(self.inner_data.len().to_string().as_bytes());
        out.push(b'@');
        out.extend_from_slice(&self.inner_data);

        out.push(b'\'');
    }
}

/// Signature header segment (`HNSHK` version 4).
///
/// Begins a signed block of segments. The `security_reference` must match the corresponding
/// `HNSHA` footer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnshk {
    /// Segment number within the message.
    pub seg_num: u16,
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
    #[allow(clippy::too_many_arguments)]
    pub fn one_step<T, U, V, W, X, Y>(
        seg_num: u16,
        security_reference: T,
        security_ref_number: u32,
        bank_code: U,
        user_id: V,
        system_id: W,
        date: X,
        time: Y,
    ) -> Self
    where
        T: Into<String>,
        U: Into<String>,
        V: Into<String>,
        W: Into<String>,
        X: Into<String>,
        Y: Into<String>,
    {
        let bank_code = bank_code.into();
        let user_id = user_id.into();
        Self {
            seg_num,
            security_profile: SecurityProfile::PinTanOneStep,
            security_function: SecurityFunction::OneStep,
            security_reference: security_reference.into(),
            security_area: SecurityArea::Shm,
            security_role: SecurityRole::Iss,
            security_id_details: SecurityIdDetails::software(system_id),
            security_ref_number,
            security_datetime: SecurityDatetime::security_time(date, time),
            hash_algorithm: HashAlgorithm::default(),
            signature_algorithm: SignatureAlgorithm::default(),
            key_name: KeyName::signature(&bank_code, &user_id),
        }
    }

    /// Serializes to a raw segment.
    pub fn to_raw(&self) -> RawSegment {
        RawSegment(vec![
            RawDeg(vec![
                RawDe(HNSHK_TYPE.as_bytes().to_vec()),
                RawDe(self.seg_num.to_string().into_bytes()),
                RawDe(HNSHK_VERSION.to_string().into_bytes()),
            ]),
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
        ])
    }
}

/// Signature footer segment (`HNSHA` version 2).
///
/// Completes a signed block. Contains the actual PIN (and optional TAN) for authentication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnsha {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Reference that must match the corresponding `HNSHK`.
    pub security_reference: String,
    /// Validation result (not used for PIN/TAN).
    pub validation_result: Option<Vec<u8>>,
    /// PIN and optional TAN.
    pub user_signature: UserSignature,
}

impl Hnsha {
    /// Creates a signature footer with PIN only (one-step authentication).
    pub fn pin_only<T: Into<String>, U: Into<String>>(
        seg_num: u16,
        security_reference: T,
        pin: U,
    ) -> Self {
        Self {
            seg_num,
            security_reference: security_reference.into(),
            validation_result: None,
            user_signature: UserSignature::pin_only(pin),
        }
    }

    /// Creates a signature footer with PIN and TAN (two-step authentication).
    pub fn with_tan<T: Into<String>, U: Into<String>, V: Into<String>>(
        seg_num: u16,
        security_reference: T,
        pin: U,
        tan: V,
    ) -> Self {
        Self {
            seg_num,
            security_reference: security_reference.into(),
            validation_result: None,
            user_signature: UserSignature::with_tan(pin, tan),
        }
    }

    /// Serializes to a raw segment.
    pub fn to_raw(&self) -> RawSegment {
        let degs = vec![
            RawDeg(vec![
                RawDe(HNSHA_TYPE.as_bytes().to_vec()),
                RawDe(self.seg_num.to_string().into_bytes()),
                RawDe(HNSHA_VERSION.to_string().into_bytes()),
            ]),
            RawDeg(vec![RawDe(self.security_reference.as_bytes().to_vec())]),
            match &self.validation_result {
                Some(data) => RawDeg(vec![RawDe(data.clone())]),
                None => RawDeg(Vec::new()),
            },
            self.user_signature.to_deg(),
        ];

        RawSegment(degs)
    }
}

#[cfg(test)]
mod tests {
    use super::{Hnsha, Hnshk, Hnvsd, Hnvsk};
    use crate::wire::parse_segments;

    #[test]
    fn hnvsk_serializes_to_wire_format() {
        let enc = Hnvsk::pin_tan("12345678", "testuser", "0", "20240301", "120000");
        let mut buf = Vec::new();
        enc.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNVSK:998:3+PIN:1+998+1+"));
        assert!(wire.contains(":12345678:testuser:"));
    }

    #[test]
    fn hnvsk_round_trip() {
        let enc = Hnvsk::pin_tan("12345678", "testuser", "0", "20240301", "120000");
        let mut buf = Vec::new();
        enc.to_raw().write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNVSK");
        assert_eq!(segments[0].0[1].0[0].0, b"PIN");
        assert_eq!(segments[0].0[1].0[1].0, b"1");
    }

    #[test]
    fn hnvsd_uses_binary_format() {
        let inner = b"HNSHK:2:4+stuff'";
        let container = Hnvsd::new(999, inner.to_vec());
        let mut buf = Vec::new();
        container.write(&mut buf);
        let wire = String::from_utf8_lossy(&buf);
        assert!(wire.starts_with("HNVSD:999:1+@16@"));
        assert!(wire.ends_with("'"));
    }

    #[test]
    fn hnvsd_preserves_inner_delimiters() {
        let inner = b"TEST:1:2+a+b'";
        let container = Hnvsd::new(999, inner.to_vec());
        let mut buf = Vec::new();
        container.write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[1].0[0].0, inner.as_slice());
    }

    #[test]
    fn hnshk_serializes_to_wire_format() {
        let sig = Hnshk::one_step(
            2, "REF123", 1, "12345678", "testuser", "0", "20240301", "120000",
        );
        let mut buf = Vec::new();
        sig.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNSHK:2:4+PIN:1+999+REF123+1+1+"));
    }

    #[test]
    fn hnshk_round_trip() {
        let sig = Hnshk::one_step(
            2, "REF123", 1, "12345678", "testuser", "0", "20240301", "120000",
        );
        let mut buf = Vec::new();
        sig.to_raw().write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNSHK");
        assert_eq!(segments[0].0[3].0[0].0, b"REF123");
    }

    #[test]
    fn hnsha_pin_only_serializes() {
        let footer = Hnsha::pin_only(5, "REF123", "secret");
        let mut buf = Vec::new();
        footer.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNSHA:5:2+REF123++secret'"));
    }

    #[test]
    fn hnsha_with_tan_serializes() {
        let footer = Hnsha::with_tan(5, "REF123", "secret", "123456");
        let mut buf = Vec::new();
        footer.to_raw().write(&mut buf);
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.contains("+secret:123456'"));
    }

    #[test]
    fn hnsha_round_trip() {
        let footer = Hnsha::pin_only(5, "REF123", "secret");
        let mut buf = Vec::new();
        footer.to_raw().write(&mut buf);

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNSHA");
        assert_eq!(segments[0].0[1].0[0].0, b"REF123");
        assert_eq!(segments[0].0[3].0[0].0, b"secret");
    }

    #[test]
    fn complete_security_envelope() {
        let hnshk = Hnshk::one_step(
            2, "SECREF", 1, "12345678", "user", "0", "20240301", "120000",
        );
        let hnsha = Hnsha::pin_only(3, "SECREF", "mypin");

        let mut inner = Vec::new();
        hnshk.to_raw().write(&mut inner);
        hnsha.to_raw().write(&mut inner);

        let hnvsk = Hnvsk::pin_tan("12345678", "user", "0", "20240301", "120000");
        let hnvsd = Hnvsd::new(999, inner);

        let mut msg = Vec::new();
        hnvsk.to_raw().write(&mut msg);
        hnvsd.write(&mut msg);

        let segments = parse_segments(&msg).expect("parse succeeds");
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].0[0].0[0].0, b"HNVSK");
        assert_eq!(segments[1].0[0].0[0].0, b"HNVSD");

        let inner_data = &segments[1].0[1].0[0].0;
        let inner_segments = parse_segments(inner_data).expect("parse inner");
        assert_eq!(inner_segments.len(), 2);
        assert_eq!(inner_segments[0].0[0].0[0].0, b"HNSHK");
        assert_eq!(inner_segments[1].0[0].0[0].0, b"HNSHA");
    }
}
