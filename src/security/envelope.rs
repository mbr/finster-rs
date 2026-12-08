//! Structural codecs for FinTS signature and encryption envelopes. These do
//! not authenticate messages, decrypt data, or negotiate security profiles.
//! Callers must validate the trailer against the active profile and message.

use std::fmt;

use sec::Secret;

use crate::{
    security::{SecurityError, binary, groups, shape, text},
    segments::{hnsha::UserSignature, shared::control_reference},
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WriteError},
    },
};

pub mod encryption;
pub mod fields;
mod policy;
pub mod signature;

/// Signature material in an `HNSHA:2` trailer.
#[derive(Debug)]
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

/// A supported envelope segment body, without the common segment header.
pub enum Envelope {
    /// Signature header (`HNSHK:4`).
    SignatureHeader(signature::SignatureHeader),
    /// Signature trailer (`HNSHA:2`).
    SignatureTrailer {
        /// Identifies the corresponding signature header.
        control_reference: String,
        /// Authentication supplied by the signer.
        authentication: Authentication,
    },
    /// Encryption header (`HNVSK:3`).
    EncryptionHeader(encryption::EncryptionHeader),
    /// Opaque encrypted data or plaintext inner message (`HNVSD:1`).
    Data(Secret<Vec<u8>>),
}

impl fmt::Debug for Envelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(self.schema().0).finish_non_exhaustive()
    }
}

/// Decodes a supported segment from [`crate::parse_message`], retaining
/// neither the segment number nor the raw message. Binary fields require
/// binary framing; untagged raw segments cannot establish that framing.
pub fn decode(s: &ParsedSegment) -> Result<Envelope, SecurityError> {
    let schema = (s.seg_type(), s.version());
    if !matches!(
        schema,
        ("HNSHK", 4) | ("HNSHA", 2) | ("HNVSK", 3) | ("HNVSD", 1)
    ) {
        return Err(SecurityError::Unsupported);
    }
    if s.reference().is_some() || !valid_number(s.seg_type(), s.seg_num()) {
        return Err(SecurityError::Field("envelope header"));
    }
    let body = match schema.0 {
        "HNSHK" => Ok(Envelope::SignatureHeader(
            signature::SignatureHeader::decode(s)?,
        )),
        "HNSHA" => trailer(s),
        "HNVSK" => Ok(Envelope::EncryptionHeader(
            encryption::EncryptionHeader::decode(s)?,
        )),
        "HNVSD" => {
            groups(s, 1, 1)?;
            shape(s, 0, 1, 1)?;
            Ok(Envelope::Data(Secret::new(
                binary(s, 0, 0, MAX_BINARY_LENGTH)?.to_vec(),
            )))
        }
        _ => Err(SecurityError::Unsupported),
    }?;
    body.validate_header()?;
    Ok(body)
}

/// Checks the fixed outer envelope positions (Formals B.8).
fn valid_number(kind: &str, number: u16) -> bool {
    match kind {
        "HNVSK" => number == 998,
        "HNVSD" => number == 999,
        _ => true,
    }
}

/// Reads the trailer layouts in HBCI B.5.2 and Secoder C.2.8.
fn trailer(s: &ParsedSegment) -> Result<Envelope, SecurityError> {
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
    Ok(Envelope::SignatureTrailer {
        control_reference: reference,
        authentication,
    })
}

impl Envelope {
    /// Checks constraints that can be resolved without external profile state.
    fn validate_header(&self) -> Result<(), WriteError> {
        match self {
            Self::SignatureHeader(h) => policy::signature(h),
            Self::EncryptionHeader(h) => policy::encryption(h),
            _ => Ok(()),
        }
    }

    /// Returns the FinTS segment identifier and version.
    pub fn schema(&self) -> (&'static str, u16) {
        match self {
            Self::SignatureHeader(_) => ("HNSHK", 4),
            Self::SignatureTrailer { .. } => ("HNSHA", 2),
            Self::EncryptionHeader(_) => ("HNVSK", 3),
            Self::Data(_) => ("HNVSD", 1),
        }
    }

    /// Appends a complete segment; the message is unchanged on error.
    pub fn write_to(&self, number: u16, msg: &mut MessageWriter<'_>) -> Result<(), WriteError> {
        let (kind, version) = self.schema();
        if !valid_number(kind, number) {
            return Err(WriteError::InvalidHeader);
        }
        self.validate_header()?;
        msg.append_segment(kind, number, version, |seg| self.write(seg))
    }

    /// Encodes the body in its schema-defined field order.
    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        match self {
            Self::SignatureHeader(header) => header.write(seg),
            Self::EncryptionHeader(header) => header.write(seg),
            Self::Data(data) => {
                if !(1..=MAX_BINARY_LENGTH).contains(&data.reveal().len()) {
                    return Err(WriteError::InvalidField("encrypted data"));
                }
                seg.deg().de_binary(data.reveal());
                Ok(())
            }
            Self::SignatureTrailer {
                control_reference: reference,
                authentication,
            } => {
                seg.deg().de(control_reference(reference)?);
                match authentication {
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
    }
}
