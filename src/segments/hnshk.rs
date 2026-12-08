//! Signature header segment (`HNSHK`).

use crate::{
    segments::{
        Segment, SegmentPayload,
        shared::{
            KeyName, KeyType, SecurityDatetime, SecurityFunction, SecurityIdDetails,
            SecurityProfile, SecurityRole, control_reference,
        },
    },
    wire::writer::{DegWriter, SegmentWriter, WireText, WriteDe, WriteDeg, WriteError},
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

impl WriteDe for SecurityArea {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Shm => out.push(b'1'),
            Self::Shh => out.push(b'2'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDe for HashUsage {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::OwnerHash => out.push(b'1'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDe for HashAlgorithmId {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::PinTanDummy => out.extend_from_slice(b"999"),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDe for AlgorithmParamName {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Standard => out.push(b'1'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDeg for HashAlgorithm {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        deg.de(self.usage).de(self.algorithm).de(self.param);
        Ok(())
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

impl WriteDe for SignatureUsage {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::OwnerSignature => out.push(b'6'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDe for SignatureAlgorithmId {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Rsa => out.extend_from_slice(b"10"),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDe for SignatureMode {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Iso9796 => out.extend_from_slice(b"16"),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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

impl WriteDeg for SignatureAlgorithm {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        deg.de(self.usage).de(self.algorithm).de(self.mode);
        Ok(())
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

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        match (&self.security_profile, &self.security_function) {
            (SecurityProfile::PinTanOneStep, SecurityFunction::OneStep) => {}
            (SecurityProfile::PinTanTwoStep, SecurityFunction::TanMethod(code))
                if matches!(code.as_bytes(), [b'9', b'0'..=b'9', b'0'..=b'9'])
                    && code.as_str() <= "997" => {}
            _ => return Err(WriteError::InvalidField("signature profile and function")),
        }
        if self.security_area != SecurityArea::Shm {
            return Err(WriteError::InvalidField("signature application area"));
        }
        if matches!(self.security_role, SecurityRole::Unknown(_)) {
            return Err(WriteError::InvalidField("security supplier role"));
        }
        if self.key_name.key_type != KeyType::Signature {
            return Err(WriteError::InvalidField("signature key type"));
        }
        seg.write_deg(&self.security_profile)?;
        seg.deg().de(WireText::an(self.security_function.code())?);
        seg.deg().de(control_reference(&self.security_reference)?);
        seg.deg().de(self.security_area);
        seg.deg().de(self.security_role);
        seg.write_deg(&self.security_id_details)?;
        seg.deg().de(self.security_ref_number);
        seg.write_deg(&self.security_datetime)?;
        seg.write_deg(&self.hash_algorithm)?;
        seg.write_deg(&self.signature_algorithm)?;
        seg.write_deg(&self.key_name)
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::Hnshk;
    use crate::wire::{parse_segments, writer::MessageWriter};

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
        sig.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write header");
        let wire = String::from_utf8(buf).expect("valid UTF-8");
        assert!(wire.starts_with("HNSHK:2:4+PIN:1+999+REF123+1+1+"));
    }

    #[test]
    fn round_trip() {
        let mut sig = Hnshk::one_step(
            2,
            "REF123",
            1,
            "12345678",
            "testuser",
            "0",
            date(2024, 3, 1).at(12, 0, 0, 0),
        );
        sig.inner.security_reference = "A+B".into();
        let mut buf = Vec::new();
        sig.write_to(&mut MessageWriter::new(&mut buf))
            .expect("write header");

        let segments = parse_segments(&buf).expect("parse succeeds");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].0[0].0[0].0, b"HNSHK");
        assert_eq!(segments[0].0[3].0[0].0, b"A+B");
        assert_eq!(segments[0].0[4].0[0].0, b"1");
    }
}
