//! Structural codecs for FinTS signature and encryption envelopes. These do
//! not authenticate messages, decrypt data, or negotiate security profiles.
//! Callers must validate the trailer against the active profile and message.

use std::fmt;

use sec::Secret;

use self::{
    encryption::EncryptionAlgorithm,
    fields::{Certificate, Identification, KeyName, SecurityProfile, Timestamp},
    signature::{HashAlgorithm, SignatureAlgorithm},
};
use crate::segments::{SegmentPayload, hnsha::UserSignature};

pub mod encryption;
mod field_values;
pub mod fields;
mod header_values;
mod policy;
pub mod signature;
mod values;

/// Describes the signing context; decoding it does not authenticate a signature.
#[derive(Clone, Eq, PartialEq)]
pub struct Hnshk4 {
    /// Security procedure and version.
    pub profile: SecurityProfile,
    /// Requested security function.
    pub function: String,
    /// Pairs this header with its signature trailer.
    pub control_reference: String,
    /// Role of the security supplier.
    pub role: String,
    /// Identifies the signer and security medium.
    pub identification: Identification,
    /// Signature counter, up to sixteen decimal digits.
    pub reference_number: u64,
    /// Security date and time.
    pub timestamp: Timestamp,
    /// Hash operation used to form the digest.
    pub hash: HashAlgorithm,
    /// Signature operation applied to the digest.
    pub signature: SignatureAlgorithm,
    /// Identifies the signing key.
    pub key_name: KeyName,
    /// Certificate supplied by the signer, if present.
    pub certificate: Option<Certificate>,
}

/// Describes how the enclosed message data is secured and compressed.
#[derive(Clone, Eq, PartialEq)]
pub struct Hnvsk3 {
    /// Security profile for this envelope.
    pub profile: SecurityProfile,
    /// Security function code, including `998` for PIN/TAN plaintext.
    pub function: String,
    /// Role of the security supplier.
    pub role: String,
    /// Identification of the security party.
    pub identification: Identification,
    /// Time of the security operation.
    pub timestamp: Timestamp,
    /// Encryption algorithm and its transmitted parameters.
    pub algorithm: EncryptionAlgorithm,
    /// Identifies the encryption key.
    pub key_name: KeyName,
    /// Message compression function code.
    pub compression: String,
    /// Certificate supplied by the security party.
    pub certificate: Option<Certificate>,
}

/// Signature material in an `HNSHA:2` trailer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Authentication {
    /// No authentication material in this trailer. Secoder C.2.8 carries
    /// signatures in `HKAZS` or `HIAZS`; this variant establishes neither
    /// the presence nor the validity of such a signature.
    NoInlineAuthentication,
    /// A binary HBCI validation result.
    Signature(Secret<Vec<u8>>),
    /// A PIN and optionally a TAN.
    PinTan(UserSignature),
}

/// Signature trailer accompanying a signature header.
#[derive(Clone, Eq, PartialEq)]
pub struct Hnsha2 {
    /// Identifies the corresponding signature header.
    pub control_reference: String,
    /// Authentication supplied by the signer.
    pub authentication: Authentication,
}

impl fmt::Debug for Hnsha2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(Self::TYPE).finish_non_exhaustive()
    }
}

/// Opaque encrypted data or plaintext inner message.
#[derive(Clone, Debug, ::serde::Deserialize, Eq, PartialEq, ::serde::Serialize)]
pub struct Hnvsd1 {
    /// Serialized inner message bytes.
    #[serde(with = "values::encrypted_data")]
    pub data: Secret<Vec<u8>>,
}

impl SegmentPayload for Hnsha2 {
    const TYPE: &'static str = "HNSHA";
    const VERSION: u16 = 2;
}

impl SegmentPayload for Hnvsd1 {
    const TYPE: &'static str = "HNVSD";
    const VERSION: u16 = 1;
}
