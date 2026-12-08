//! Encryption header segment (`HNVSK`).

use crate::{
    segments::{
        Segment, SegmentPayload,
        shared::{
            KeyName, KeyType, SecurityDatetime, SecurityFunction, SecurityIdDetails,
            SecurityProfile, SecurityRole,
        },
    },
    wire::writer::{SegmentWriter, WireText, WriteDe, WriteError},
};

/// Compression function for message data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompressionFunction {
    /// No compression (code "0").
    None,
    /// Unrecognized compression from bank response.
    Unknown(u8),
}

impl WriteDe for CompressionFunction {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::None => out.push(b'0'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
        }
    }
}

/// Encryption header payload (`HNVSK` version 3).
///
/// PIN/TAN sends plaintext in the envelope and relies on transport security.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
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
        Segment::new(
            998,
            Self {
                security_profile: SecurityProfile::PinTanOneStep,
                security_function: SecurityFunction::DummyEncryption,
                security_role: SecurityRole::Iss,
                security_id_details: SecurityIdDetails::software(system_id),
                security_datetime: SecurityDatetime::security_time(datetime),
                key_name: KeyName::encryption(bank_code, user_id),
                compression_function: CompressionFunction::None,
            },
        )
    }

    /// Checks the header describes a plaintext, uncompressed PIN/TAN request.
    fn validate(&self) -> Result<(), WriteError> {
        if self.security_function != SecurityFunction::DummyEncryption {
            return Err(WriteError::InvalidField("encryption function"));
        }
        if self.security_role != SecurityRole::Iss {
            return Err(WriteError::InvalidField("security supplier role"));
        }
        if self.key_name.key_type != KeyType::Encryption {
            return Err(WriteError::InvalidField("encryption key type"));
        }
        if self.compression_function != CompressionFunction::None {
            return Err(WriteError::InvalidField("compression function"));
        }
        Ok(())
    }
}

impl SegmentPayload for Hnvsk {
    const TYPE: &'static str = "HNVSK";
    const VERSION: u16 = 3;

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        self.validate()?;
        seg.write_deg(&self.security_profile)?;
        seg.deg().de(WireText::an(self.security_function.code())?);
        seg.deg().de(self.security_role);
        seg.write_deg(&self.security_id_details)?;
        seg.write_deg(&self.security_datetime)?;
        // PIN/TAN B.9.9: the binary filler is the key parameter, not the IV.
        // The IV identifier is present but its optional value must be absent.
        seg.deg()
            .de(2u16)
            .de(2u16)
            .de(13u16)
            .de_binary(&[0; 8])
            .de(5u16)
            .de(1u16);
        seg.write_deg(&self.key_name)?;
        seg.deg().de(self.compression_function);
        Ok(())
    }
}
