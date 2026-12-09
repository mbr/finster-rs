//! Shared types used by multiple security segments.

use jiff::civil::DateTime;

use crate::{
    field::CountryCode,
    wire::writer::{DegWriter, WireText, WriteDe, WriteDeg, WriteError},
};

/// Writes the institute identifier for the supported German banking profile.
pub(crate) fn write_bank_id(
    deg: &mut DegWriter,
    country: CountryCode,
    bank_code: &str,
) -> Result<(), WriteError> {
    if country != CountryCode::GERMANY {
        return Err(WriteError::InvalidField("country"));
    }
    let blz = bank_code.trim_matches(' ');
    if blz.len() != 8 || !blz.bytes().all(|b| b.is_ascii_digit()) {
        return Err(WriteError::InvalidField("bank code"));
    }
    deg.de(b"280".as_slice()).de(blz.as_bytes());
    Ok(())
}

/// Validates the mandatory nonzero control reference shared by header and footer.
pub(crate) fn control_reference(text: &str) -> Result<WireText<'_>, WriteError> {
    if text.trim_matches(' ') == "0" {
        return Err(WriteError::InvalidField("security control reference"));
    }
    WireText::an_required(text, 14, "security control reference")
}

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
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        let (method, version): (&str, &str) = match self {
            Self::PinTanOneStep => ("PIN", "1"),
            Self::PinTanTwoStep => ("PIN", "2"),
            Self::Unknown { .. } => return Err(WriteError::InvalidField("security profile")),
        };
        deg.de(WireText::an(method)?).de(WireText::an(version)?);
        Ok(())
    }
}

/// Role of the security supplier (not the message sender/receiver identifier).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityRole {
    /// Issuer of the security information (code "1").
    Iss,
    /// Co-signer (code "3").
    Con,
    /// Witness (code "4").
    Wit,
    /// Unrecognized role from bank response.
    Unknown(u8),
}

impl WriteDe for SecurityRole {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Iss => out.push(b'1'),
            Self::Con => out.push(b'3'),
            Self::Wit => out.push(b'4'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
        }
    }
}

/// Direction of the message with respect to the customer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityParty {
    /// Customer sending to bank (MS).
    MessageSender,
    /// Customer receiving from bank (MR).
    MessageReceiver,
}

/// Identifies the party responsible for a security operation (signing or encryption).
///
/// Used in `HNVSK` and `HNSHK` segments to identify who created the signature or encryption. For
/// software clients using PIN/TAN, this typically contains the `MS` identifier, no CID, and either
/// `"0"` (first connection) or a bank-assigned system ID (subsequent connections).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityIdDetails {
    /// Party's role in the security operation.
    pub role: SecurityParty,
    /// Card identification for chipcard-based auth, empty for software clients.
    pub cid: Option<Vec<u8>>,
    /// Persistent system identifier. Use "0" on first connection; the bank assigns an ID to
    /// reuse in future sessions.
    pub system_id: String,
}

impl SecurityIdDetails {
    /// Creates identification details for a software client sending to the bank.
    pub fn software<T: Into<String>>(system_id: T) -> Self {
        Self {
            role: SecurityParty::MessageSender,
            cid: None,
            system_id: system_id.into(),
        }
    }
}

impl WriteDeg for SecurityIdDetails {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        if self.role != SecurityParty::MessageSender || self.cid.is_some() {
            return Err(WriteError::InvalidField(
                "outbound PIN/TAN security identification",
            ));
        }
        deg.de(b"1".as_slice())
            .de(b"".as_slice())
            .de(WireText::an_required(&self.system_id, 30, "system ID")?);
        Ok(())
    }
}

/// Type of security timestamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DatetimeType {
    /// Security timestamp (code "1").
    Stz,
    /// Certificate revocation time (code "6").
    Crt,
    /// Unrecognized type from bank response.
    Unknown(u8),
}

impl WriteDe for DatetimeType {
    fn write_de(&self, out: &mut Vec<u8>) {
        match self {
            Self::Stz => out.push(b'1'),
            Self::Crt => out.push(b'6'),
            Self::Unknown(code) => [*code].as_slice().write_de(out),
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
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        if self.datetime_type != DatetimeType::Stz || self.datetime.year() < 0 {
            return Err(WriteError::InvalidField("security timestamp"));
        }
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
        deg.de(self.datetime_type)
            .de(date_str.as_bytes())
            .de(time_str.as_bytes());
        Ok(())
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
            Self::Unknown(code) => [*code].as_slice().write_de(out),
        }
    }
}

/// Key name identifying bank, user, and key for cryptographic operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyName {
    /// Country code (280 for Germany).
    pub country: CountryCode,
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
            country: CountryCode::GERMANY,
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
            country: CountryCode::GERMANY,
            bank_code: bank_code.into(),
            user_id: user_id.into(),
            key_type: KeyType::Encryption,
            key_num: 0,
            key_version: 0,
        }
    }
}

impl WriteDeg for KeyName {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        if self.key_num > 999
            || self.key_version > 999
            || matches!(self.key_type, KeyType::Unknown(_))
        {
            return Err(WriteError::InvalidField("key name"));
        }
        write_bank_id(deg, self.country, &self.bank_code)?;
        deg.de(WireText::an_required(&self.user_id, 30, "user ID")?)
            .de(self.key_type)
            .de(self.key_num)
            .de(self.key_version);
        Ok(())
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
    /// Returns the security function identifier.
    pub(crate) fn code(&self) -> &str {
        match self {
            Self::OneStep => "999",
            Self::DummyEncryption => "998",
            Self::TanMethod(code) | Self::Unknown(code) => code,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SecurityIdDetails, SecurityProfile};
    use crate::wire::writer::MessageWriter;

    /// Writes the outbound software party identifier and Latin-1 system ID.
    #[test]
    fn writes_profile_and_software_details() {
        let mut bytes = Vec::new();
        let mut msg = MessageWriter::new(&mut bytes);
        let mut seg = msg.segment("HNVSK", 998, 3).expect("valid header");
        seg.write_deg(&SecurityProfile::PinTanTwoStep)
            .expect("valid profile");
        let details = SecurityIdDetails::software("S\u{ff}:");
        seg.write_deg(&details).expect("valid details");
        drop(seg);
        assert_eq!(bytes, b"HNVSK:998:3+PIN:2+1::S\xff?:'");
    }
}
