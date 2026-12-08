//! Encodes and decodes the data element groups shared by security headers.

use jiff::civil::{Date, Time};
use sec::Secret;

use crate::{
    security::{SecurityError, binary, number, shape, text},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Identifies the security method and its parameter set.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityProfile {
    /// Three-character method identifier.
    pub method: String,
    /// Version selecting the method's parameter set.
    pub version: u32,
}

impl SecurityProfile {
    /// Reads the method and version together.
    pub(super) fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        shape(s, g, 2, 2)?;
        let method = text(s, g, 0, 3)?;
        if method.chars().count() != 3 {
            return Err(SecurityError::Field("profile method"));
        }
        Ok(Self {
            method,
            version: number(s, g, 1, 3)?,
        })
    }

    /// Writes the method and version.
    pub(super) fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.method.trim_matches(' ') != self.method
            || self.method.chars().count() != 3
            || self.version > 999
        {
            return Err(WriteError::InvalidField("security profile"));
        }
        seg.deg().de(WireText::an(&self.method)?).de(self.version);
        Ok(())
    }
}

/// Tests whether an optional field is absent rather than a binary value.
fn absent(s: &ParsedSegment, g: usize, d: usize) -> bool {
    !s.is_binary(g, d) && s.de(g, d).is_none_or(<[u8]>::is_empty)
}

/// Identifies the participant performing a security operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Identification {
    /// Sender (1) or receiver (2).
    pub party: u32,
    /// Card identifier, if a card is used.
    pub cid: Option<Secret<Vec<u8>>>,
    /// Persistent identifier assigned by the bank.
    pub system_id: Option<Secret<String>>,
}

impl Identification {
    /// Reads the security party and optional identifiers.
    pub(super) fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        shape(s, g, 1, 3)?;
        let party = number(s, g, 0, 1)?;
        if !matches!(party, 1 | 2) {
            return Err(SecurityError::Field("security party"));
        }
        let cid = if absent(s, g, 1) {
            None
        } else {
            Some(Secret::new(binary(s, g, 1, 256)?.to_vec()))
        };
        let system_id = if absent(s, g, 2) {
            None
        } else {
            Some(Secret::new(text(s, g, 2, 30)?))
        };
        Ok(Self {
            party,
            cid,
            system_id,
        })
    }

    /// Writes the identifiers with an empty CID slot when needed.
    pub(super) fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if !matches!(self.party, 1 | 2) {
            return Err(WriteError::InvalidField("security party"));
        }
        if self
            .cid
            .as_ref()
            .is_some_and(|c| !(1..=256).contains(&c.reveal().len()))
        {
            return Err(WriteError::InvalidField("CID"));
        }
        let id = self
            .system_id
            .as_ref()
            .map(|id| WireText::an_required(id.reveal(), 30, "system ID"))
            .transpose()?;
        let mut deg = seg.deg();
        deg.de(self.party);
        if let Some(cid) = &self.cid {
            deg.de_binary(cid.reveal());
        } else if id.is_some() {
            deg.de(b"".as_slice());
        }
        if let Some(id) = id {
            deg.de(id);
        }
        Ok(())
    }
}

/// Describes the meaning and local civil value of a security timestamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Timestamp {
    /// Security timestamp (1) or certificate revocation time (6).
    pub kind: u32,
    /// Local date of the operation.
    pub date: Option<Date>,
    /// Optional local time qualifying the date.
    pub time: Option<Time>,
}

/// Checks the fixed width of a digit string without dropping leading zeroes.
fn digits(value: &str, width: usize) -> bool {
    value.len() == width && value.bytes().all(|b| b.is_ascii_digit())
}

impl Timestamp {
    /// Reads a timestamp, checking calendar validity and time precision.
    pub(super) fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        shape(s, g, 1, 3)?;
        let kind = number(s, g, 0, 1)?;
        if !matches!(kind, 1 | 6) {
            return Err(SecurityError::Field("timestamp kind"));
        }
        let date = if absent(s, g, 1) {
            None
        } else {
            let raw = text(s, g, 1, 8)?;
            if !digits(&raw, 8) {
                return Err(SecurityError::Field("date"));
            }
            Some(Date::strptime("%Y%m%d", raw).map_err(|_| SecurityError::Field("date"))?)
        };
        let time = if absent(s, g, 2) {
            None
        } else {
            let raw = text(s, g, 2, 6)?;
            if date.is_none() || !digits(&raw, 6) || &raw[4..] > "59" {
                return Err(SecurityError::Field("time"));
            }
            Some(Time::strptime("%H%M%S", raw).map_err(|_| SecurityError::Field("time"))?)
        };
        Ok(Self { kind, date, time })
    }

    /// Writes the timestamp without a time zone or fractional seconds.
    pub(super) fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if !matches!(self.kind, 1 | 6)
            || self.date.is_some_and(|d| d.year() < 0)
            || self
                .time
                .is_some_and(|t| self.date.is_none() || t.subsec_nanosecond() != 0)
        {
            return Err(WriteError::InvalidField("security timestamp"));
        }
        let mut deg = seg.deg();
        deg.de(self.kind);
        if let Some(date) = self.date {
            deg.de(date.strftime("%Y%m%d").to_string().as_bytes());
        }
        if let Some(time) = self.time {
            deg.de(time.strftime("%H%M%S").to_string().as_bytes());
        }
        Ok(())
    }
}

/// Specifies the purpose of the referenced key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyType {
    /// Non-repudiation signature.
    DigitalSignature,
    /// Authentication signature.
    Signature,
    /// Encryption.
    Encryption,
}

/// Identifies a specific key at an institution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyName {
    /// Three-digit country code, including any leading zeroes.
    pub country: String,
    /// National institution identifier.
    pub bank_code: Option<String>,
    /// Owner identifier assigned by the institution.
    pub user_id: Secret<String>,
    /// Purpose of the key.
    pub key_type: KeyType,
    /// Key number within the owner's keys.
    pub key_num: u32,
    /// Generation of the key.
    pub key_version: u32,
}

impl KeyName {
    /// Reads the flattened institute identifier followed by the key reference.
    pub(super) fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        shape(s, g, 6, 6)?;
        let country = text(s, g, 0, 3)?;
        let bank_code = if absent(s, g, 1) {
            None
        } else {
            Some(text(s, g, 1, 30)?)
        };
        if !digits(&country, 3)
            || country == "280" && !bank_code.as_ref().is_some_and(|b| digits(b, 8))
        {
            return Err(SecurityError::Field("bank identifier"));
        }
        let key_type = match text(s, g, 3, 1)?.as_str() {
            "D" => KeyType::DigitalSignature,
            "S" => KeyType::Signature,
            "V" => KeyType::Encryption,
            _ => return Err(SecurityError::Field("key type")),
        };
        Ok(Self {
            country,
            bank_code,
            user_id: Secret::new(text(s, g, 2, 30)?),
            key_type,
            key_num: number(s, g, 4, 3)?,
            key_version: number(s, g, 5, 3)?,
        })
    }

    /// Writes a flattened key name while preserving country code width.
    pub(super) fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if !digits(&self.country, 3)
            || self.country == "280" && !self.bank_code.as_ref().is_some_and(|b| digits(b, 8))
        {
            return Err(WriteError::InvalidField("bank identifier"));
        }
        if self.key_num > 999 || self.key_version > 999 {
            return Err(WriteError::InvalidField("key number or version"));
        }
        let bank = match &self.bank_code {
            Some(b) => WireText::an_required(b, 30, "bank code")?,
            None => WireText::an("")?,
        };
        let owner = WireText::an_required(self.user_id.reveal(), 30, "user ID")?;
        let kind = match self.key_type {
            KeyType::DigitalSignature => b"D",
            KeyType::Signature => b"S",
            KeyType::Encryption => b"V",
        };
        seg.deg()
            .de(self.country.as_bytes())
            .de(bank)
            .de(owner)
            .de(kind.as_slice())
            .de(self.key_num)
            .de(self.key_version);
        Ok(())
    }
}

/// Carries an opaque certificate and its wire-format identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    /// ZKA (1), UN/EDIFACT (2), or X.509 v3 (3).
    pub kind: u32,
    /// Uninterpreted certificate bytes.
    pub content: Secret<Vec<u8>>,
}

impl Certificate {
    /// Reads a size-bounded binary certificate.
    pub(super) fn decode(s: &ParsedSegment, g: usize) -> Result<Self, SecurityError> {
        shape(s, g, 2, 2)?;
        let kind = number(s, g, 0, 1)?;
        if !(1..=3).contains(&kind) {
            return Err(SecurityError::Field("certificate type"));
        }
        Ok(Self {
            kind,
            content: Secret::new(binary(s, g, 1, 4096)?.to_vec()),
        })
    }

    /// Writes the certificate bytes with a binary length prefix.
    pub(super) fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if !(1..=3).contains(&self.kind) || !(1..=4096).contains(&self.content.reveal().len()) {
            return Err(WriteError::InvalidField("certificate"));
        }
        seg.deg().de(self.kind).de_binary(self.content.reveal());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Certificate, Identification, Timestamp};
    use crate::{parse_message, wire::ParsedSegment};

    /// Wraps an isolated field group in a lexically valid segment.
    fn segment(group: &str) -> ParsedSegment {
        parse_message(format!("HNSHK:2:4+{group}'").as_bytes())
            .expect("valid wire framing")
            .pop()
            .expect("one segment")
    }

    #[test]
    fn validates_optional_date_and_time() {
        for valid in ["1", "1:20240229", "1:20240229:000001"] {
            assert!(Timestamp::decode(&segment(valid), 0).is_ok(), "{valid}");
        }
        for invalid in [
            "1::000001",
            "1:20230229",
            "1:20240229:000060",
            "1:@8@20240229",
        ] {
            assert!(
                Timestamp::decode(&segment(invalid), 0).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn distinguishes_absent_text_from_binary_identifiers() {
        assert!(Identification::decode(&segment("2::system"), 0).is_ok());
        assert!(Identification::decode(&segment("2:@0@:system"), 0).is_err());
        assert!(Identification::decode(&segment("2:card"), 0).is_err());
        assert!(Certificate::decode(&segment("3:certificate"), 0).is_err());
    }
}
