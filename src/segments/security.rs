//! Security segments for PIN/TAN authentication (HNVSK, HNVSD, HNSHK, HNSHA).
//!
//! FinTS uses a layered security model where messages are wrapped in encryption (HNVSK/HNVSD)
//! and signature (HNSHK/HNSHA) segments. For PIN/TAN over HTTPS, the encryption is nominal
//! (dummy values) since transport security is provided by TLS.

use super::deg::{KeyName, SecurityDatetime, SecurityIdDetails, SecurityProfile, UserSignature};
use crate::wire::{RawDe, RawDeg, RawSegment};

/// Segment type identifier for encryption header.
pub const HNVSK_TYPE: &str = "HNVSK";

/// Segment version for HNVSK.
pub const HNVSK_VERSION: u16 = 3;

/// Segment type identifier for encrypted data.
pub const HNVSD_TYPE: &str = "HNVSD";

/// Segment version for HNVSD.
pub const HNVSD_VERSION: u16 = 1;

/// Segment type identifier for signature header.
pub const HNSHK_TYPE: &str = "HNSHK";

/// Segment version for HNSHK.
pub const HNSHK_VERSION: u16 = 4;

/// Segment type identifier for signature footer.
pub const HNSHA_TYPE: &str = "HNSHA";

/// Segment version for HNSHA.
pub const HNSHA_VERSION: u16 = 2;

/// Dummy encryption algorithm parameters for PIN/TAN mode.
///
/// These values indicate no actual encryption is performed (security via TLS transport).
#[derive(Clone, Debug, Eq, PartialEq)]
struct EncryptionAlgorithm {
    /// Algorithm usage ("2" = owner symmetric).
    usage: String,
    /// Operation mode ("2" = CBC).
    mode: String,
    /// Algorithm identifier ("13" = 2-Key-Triple-DES, dummy).
    algorithm: String,
    /// Initialization vector (8 bytes, all zeros for dummy).
    iv: Vec<u8>,
    /// Key derivation ("5" = no derivation).
    key_derivation: String,
    /// Algorithm parameter type ("1" = IV).
    param_type: String,
    /// Algorithm parameter name ("1" = standard).
    param_name: String,
}

impl Default for EncryptionAlgorithm {
    fn default() -> Self {
        Self {
            usage: "2".to_owned(),
            mode: "2".to_owned(),
            algorithm: "13".to_owned(),
            iv: vec![0; 8],
            key_derivation: "5".to_owned(),
            param_type: "1".to_owned(),
            param_name: "1".to_owned(),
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

/// Dummy hash algorithm parameters for PIN/TAN mode.
#[derive(Clone, Debug, Eq, PartialEq)]
struct HashAlgorithm {
    /// Hash usage ("1" = owner hash).
    usage: String,
    /// Hash algorithm ("999" = PIN/TAN dummy).
    algorithm: String,
    /// Algorithm parameter ("1" = standard).
    param: String,
}

impl Default for HashAlgorithm {
    fn default() -> Self {
        Self {
            usage: "1".to_owned(),
            algorithm: "999".to_owned(),
            param: "1".to_owned(),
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

/// Signature algorithm parameters for PIN/TAN mode.
#[derive(Clone, Debug, Eq, PartialEq)]
struct SignatureAlgorithm {
    /// Algorithm usage ("6" = owner signature).
    usage: String,
    /// Algorithm identifier ("10" = RSA, "16" = PIN/TAN dummy).
    algorithm: String,
    /// Operation mode ("16" = ISO 9796-1).
    mode: String,
}

impl Default for SignatureAlgorithm {
    fn default() -> Self {
        Self {
            usage: "6".to_owned(),
            algorithm: "10".to_owned(),
            mode: "16".to_owned(),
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

/// Encryption header segment (HNVSK version 3).
///
/// Wraps the "encrypted" portion of the message. For PIN/TAN, no actual encryption occurs;
/// this segment uses dummy algorithm parameters since transport security is provided by TLS.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnvsk {
    /// Segment number (typically 998).
    pub seg_num: u16,
    /// Security profile (PIN:1 or PIN:2).
    pub security_profile: SecurityProfile,
    /// Security function ("998" for dummy encryption).
    pub security_function: String,
    /// Security role ("1" = ISS/issuer).
    pub security_role: String,
    /// Sender identification.
    pub security_id_details: SecurityIdDetails,
    /// Timestamp for security operation.
    pub security_datetime: SecurityDatetime,
    /// Encryption algorithm parameters (dummy values).
    encryption_algorithm: EncryptionAlgorithm,
    /// Key identification.
    pub key_name: KeyName,
    /// Compression function ("0" = none).
    pub compression_function: String,
}

impl Hnvsk {
    /// Creates an encryption header for PIN/TAN one-step authentication.
    pub fn pin_tan(
        bank_code: impl Into<String>,
        user_id: impl Into<String>,
        system_id: impl Into<String>,
        date: impl Into<String>,
        time: impl Into<String>,
    ) -> Self {
        let bank_code = bank_code.into();
        let user_id = user_id.into();
        Self {
            seg_num: 998,
            security_profile: SecurityProfile::PinTanOneStep,
            security_function: "998".to_owned(),
            security_role: "1".to_owned(),
            security_id_details: SecurityIdDetails::software(system_id),
            security_datetime: SecurityDatetime::security_time(date, time),
            encryption_algorithm: EncryptionAlgorithm::default(),
            key_name: KeyName::encryption(&bank_code, &user_id),
            compression_function: "0".to_owned(),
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

/// Encrypted data container segment (HNVSD version 1).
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
    /// Unlike other segments that use `to_raw().write()`, HNVSD must use binary format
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

/// Signature header segment (HNSHK version 4).
///
/// Begins a signed block of segments. The `security_reference` must match the corresponding
/// HNSHA footer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnshk {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Security profile (PIN:1 or PIN:2).
    pub security_profile: SecurityProfile,
    /// Security function ("999" for one-step, or TAN method code for two-step).
    pub security_function: String,
    /// Random reference that pairs with HNSHA.
    pub security_reference: String,
    /// Security application area ("1" = signature header/message).
    pub security_area: String,
    /// Security role ("1" = ISS/issuer).
    pub security_role: String,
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
    pub fn one_step(
        seg_num: u16,
        security_reference: impl Into<String>,
        security_ref_number: u32,
        bank_code: impl Into<String>,
        user_id: impl Into<String>,
        system_id: impl Into<String>,
        date: impl Into<String>,
        time: impl Into<String>,
    ) -> Self {
        let bank_code = bank_code.into();
        let user_id = user_id.into();
        Self {
            seg_num,
            security_profile: SecurityProfile::PinTanOneStep,
            security_function: "999".to_owned(),
            security_reference: security_reference.into(),
            security_area: "1".to_owned(),
            security_role: "1".to_owned(),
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

/// Signature footer segment (HNSHA version 2).
///
/// Completes a signed block. Contains the actual PIN (and optional TAN) for authentication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hnsha {
    /// Segment number within the message.
    pub seg_num: u16,
    /// Reference that must match the corresponding HNSHK.
    pub security_reference: String,
    /// Validation result (not used for PIN/TAN).
    pub validation_result: Option<Vec<u8>>,
    /// PIN and optional TAN.
    pub user_signature: UserSignature,
}

impl Hnsha {
    /// Creates a signature footer with PIN only (one-step authentication).
    pub fn pin_only(
        seg_num: u16,
        security_reference: impl Into<String>,
        pin: impl Into<String>,
    ) -> Self {
        Self {
            seg_num,
            security_reference: security_reference.into(),
            validation_result: None,
            user_signature: UserSignature::pin_only(pin),
        }
    }

    /// Creates a signature footer with PIN and TAN (two-step authentication).
    pub fn with_tan(
        seg_num: u16,
        security_reference: impl Into<String>,
        pin: impl Into<String>,
        tan: impl Into<String>,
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
