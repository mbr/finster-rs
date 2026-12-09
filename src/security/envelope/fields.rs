//! Data element groups shared by security headers.

use jiff::civil::{Date, Time};
use sec::Secret;

use crate::field::BankId;

/// Identifies the security method and its parameter set.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityProfile {
    /// Three-character method identifier.
    pub method: String,
    /// Version selecting the method's parameter set.
    pub version: u32,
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
    /// Institution to which the key belongs.
    pub bank: BankId,
    /// Owner identifier assigned by the institution.
    pub user_id: Secret<String>,
    /// Purpose of the key.
    pub key_type: KeyType,
    /// Key number within the owner's keys.
    pub key_num: u32,
    /// Generation of the key.
    pub key_version: u32,
}

/// Carries an opaque certificate and its wire-format identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    /// ZKA (1), UN/EDIFACT (2), or X.509 v3 (3).
    pub kind: u32,
    /// Uninterpreted certificate bytes.
    pub content: Secret<Vec<u8>>,
}
