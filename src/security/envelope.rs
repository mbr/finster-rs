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
use crate::{
    security::{SecurityError, binary, groups, shape, text},
    segments::{SegmentPayload, hnsha::UserSignature, shared::control_reference},
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
};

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

/// Checks the reference and fixed envelope position (Formals B.8).
fn header(s: &ParsedSegment, position: Option<u16>) -> Result<(), SecurityError> {
    if s.reference().is_some() || position.is_some_and(|n| n != s.seg_num()) {
        return Err(SecurityError::Field("envelope header"));
    }
    Ok(())
}

impl SegmentPayload for Hnsha2 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HNSHA";
    const VERSION: u16 = 2;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        header(s, None)?;
        groups(s, 1, 3)?;
        shape(s, 0, 1, 1)?;
        let reference = text(s, 0, 0, 14)?;
        control_reference(&reference).map_err(|_| SecurityError::Field("control reference"))?;
        let authentication = if s.deg(1).is_none() {
            Authentication::NoInlineAuthentication
        } else if s.deg(2).is_some() {
            shape(s, 1, 0, 0)?;
            shape(s, 2, 1, 2)?;
            let pin = Secret::new(text(s, 2, 0, 99)?);
            let tan = s
                .de(2, 1)
                .map(|_| text(s, 2, 1, 99).map(Secret::new))
                .transpose()?;
            Authentication::PinTan(UserSignature { pin, tan })
        } else {
            shape(s, 1, 1, 1)?;
            Authentication::Signature(Secret::new(binary(s, 1, 0, 512)?.to_vec()))
        };
        Ok(Self {
            control_reference: reference,
            authentication,
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        seg.deg().de(control_reference(&self.control_reference)?);
        match &self.authentication {
            Authentication::NoInlineAuthentication => Ok(()),
            Authentication::Signature(bytes) => {
                if !(1..=512).contains(&bytes.reveal().len()) {
                    return Err(WriteError::InvalidField("validation result"));
                }
                seg.deg().de_binary(bytes.reveal());
                Ok(())
            }
            Authentication::PinTan(credentials) => {
                seg.deg();
                seg.write_deg(credentials)
            }
        }
    }
}

impl SegmentPayload for Hnvsd1 {
    type DecodeError = SecurityError;
    const TYPE: &'static str = "HNVSD";
    const VERSION: u16 = 1;

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        header(s, Some(999))?;
        groups(s, 1, 1)?;
        shape(s, 0, 1, 1)?;
        Ok(Self {
            data: Secret::new(binary(s, 0, 0, MAX_BINARY_LENGTH)?.to_vec()),
        })
    }

    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        if !(1..=MAX_BINARY_LENGTH).contains(&self.data.reveal().len()) {
            return Err(WriteError::InvalidField("encrypted data"));
        }
        seg.deg().de_binary(self.data.reveal());
        Ok(())
    }
}
