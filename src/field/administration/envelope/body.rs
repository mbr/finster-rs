//! Positional body records for message boundaries and synchronization.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::{MessageReference, SyncData};
use crate::{
    segments::{hi::Hisyn4, hn::Hnhbk3},
    serde::Error,
    wire::writer::WireText,
};

/// Validates a positive message number in either direction.
pub(crate) mod msg_num {
    use super::{Deserialize, Deserializer, Error, Serializer, de, ser};

    /// Checks the range of a FinTS message number.
    fn checked_number(n: u16) -> Result<u16, Error> {
        (1..=9999)
            .contains(&n)
            .then_some(n)
            .ok_or(Error::Invalid("message number"))
    }

    /// Writes a validated message number.
    pub fn serialize<S: Serializer>(n: &u16, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u16(checked_number(*n).map_err(ser::Error::custom)?)
    }

    /// Reads a canonical four-digit-or-shorter message number.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
        checked_number(u16::deserialize(d)?).map_err(de::Error::custom)
    }
}

/// Enforces the envelope identifier length on canonical Latin-1 text.
pub(super) mod identifier {
    use super::{Deserialize, Deserializer, Serializer, WireText, de, ser};

    /// Writes a required identifier using the standard text convention.
    pub fn serialize<S: Serializer>(v: &str, s: S) -> Result<S::Ok, S::Error> {
        WireText::an_required(v, 30, "identifier").map_err(ser::Error::custom)?;
        s.serialize_str(v)
    }

    /// Rejects oversized identifiers after lexical validation.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let v = String::deserialize(d)?;
        WireText::an_required(&v, 30, "identifier").map_err(de::Error::custom)?;
        Ok(v)
    }
}

/// Represents the fixed protocol marker explicitly on the wire.
#[derive(Deserialize, Serialize)]
pub(crate) struct Header {
    /// Twelve ASCII digits, including leading zeroes.
    #[serde(serialize_with = "write_size")]
    size: String,
    /// FinTS protocol version.
    protocol: u16,
    /// Dialog identifier.
    #[serde(with = "identifier")]
    dialog: String,
    /// Current message number.
    #[serde(with = "msg_num")]
    number: u16,
    /// Original request for bank messages.
    reference: Option<MessageReference>,
}

/// Refuses sizes which cannot fit the fixed-width prefix.
fn write_size<S: Serializer>(size: &str, s: S) -> Result<S::Ok, S::Error> {
    if size.len() != 12 {
        return Err(ser::Error::custom("invalid message size"));
    }
    s.serialize_str(size)
}

impl From<Hnhbk3> for Header {
    fn from(value: Hnhbk3) -> Self {
        Self {
            size: format!("{:012}", value.message_size),
            protocol: 300,
            dialog: value.dialog_id,
            number: value.message_number,
            reference: value.reference,
        }
    }
}

impl TryFrom<Header> for Hnhbk3 {
    type Error = Error;

    fn try_from(v: Header) -> Result<Self, Self::Error> {
        if v.protocol != 300 || v.size.len() != 12 || !v.size.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::Invalid("protocol version or message size"));
        }
        Ok(Self {
            message_size: v.size.parse().map_err(|_| Error::Invalid("message size"))?,
            dialog_id: v.dialog,
            message_number: v.number,
            reference: v.reference,
        })
    }
}

/// Selects one synchronization mode through the positions of present groups.
#[derive(Default, Deserialize, Serialize)]
pub(super) struct Sync {
    /// Assigned identifier for mode zero.
    system: Option<Identifier>,
    /// Message number for mode one.
    number: Option<Number>,
    /// Signature counter for mode two.
    signing: Option<Counter>,
    /// Second signature counter for mode two.
    digital: Option<Counter>,
}

/// Checked identifier in an optional group.
#[derive(Deserialize, Serialize)]
struct Identifier(#[serde(with = "identifier")] String);

/// Checked message number in an optional group.
#[derive(Deserialize, Serialize)]
struct Number(#[serde(with = "msg_num")] u16);

/// A signature counter with up to sixteen digits.
#[derive(Deserialize, Serialize)]
struct Counter(#[serde(serialize_with = "write_counter", deserialize_with = "read_counter")] u64);

/// Checks that a counter fits the protocol width.
fn counter(value: u64) -> Result<u64, Error> {
    (value < 10u64.pow(16))
        .then_some(value)
        .ok_or(Error::Invalid("security reference"))
}

/// Writes the checked decimal counter.
fn write_counter<S: Serializer>(n: &u64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u64(counter(*n).map_err(ser::Error::custom)?)
}

/// Reads the checked decimal counter.
fn read_counter<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    counter(u64::deserialize(d)?).map_err(de::Error::custom)
}

impl From<SyncData> for Sync {
    fn from(v: SyncData) -> Self {
        match v {
            SyncData::SystemId(id) => Self {
                system: Some(Identifier(id)),
                ..Self::default()
            },
            SyncData::MessageNumber(n) => Self {
                number: Some(Number(n)),
                ..Self::default()
            },
            SyncData::SecurityReferences { signing, digital } => Self {
                signing: Some(Counter(signing)),
                digital: digital.map(Counter),
                ..Self::default()
            },
        }
    }
}

impl TryFrom<Sync> for SyncData {
    type Error = Error;

    fn try_from(v: Sync) -> Result<Self, Self::Error> {
        match (v.system, v.number, v.signing, v.digital) {
            (Some(Identifier(id)), None, None, None) => Ok(Self::SystemId(id)),
            (None, Some(Number(n)), None, None) => Ok(Self::MessageNumber(n)),
            (None, None, Some(Counter(signing)), digital) => Ok(Self::SecurityReferences {
                signing,
                digital: digital.map(|n| n.0),
            }),
            _ => Err(Error::Invalid("inconsistent synchronization fields")),
        }
    }
}

impl Serialize for Hisyn4 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.data.serialize(s)
    }
}
