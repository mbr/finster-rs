//! Version-specific codecs for FinTS administrative segment bodies.
//!
//! Decode transmitted bytes with [`crate::parse_message`] before applying a
//! family codec, so the schema can distinguish text from binary fields. These
//! codecs operate on individual segments, not whole-dialog sequencing rules.
//!
//! [`try_decode`] selects by both identifier and version. [`Body::encode`]
//! writes a typed body with its common segment number and optional reference.
//! Security envelopes, key exchange and business-transaction payloads are not
//! administration bodies. A historical version is not inferred from a newer
//! schema. Feedback parameters and account-extension text are retained without
//! interpreting code-specific bank instructions or embedded JSON.

pub mod envelope;
pub mod feedback;
pub mod misc;
pub mod parameters;
pub mod profiles;
pub mod status;

use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, WriteError},
};

/// A decoded Formals administrative segment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Body {
    /// A message header, including the optional reference message.
    Header(envelope::MessageHeader),
    /// A message trailer.
    Trailer(envelope::MessageTrailer),
    /// The bank's response to a synchronization request.
    Synchronization(envelope::SyncResponse),
    /// Message-wide or segment-specific return codes.
    Feedback(feedback::Feedback),
    /// Bank, account or user parameters.
    Parameters(parameters::ParameterData),
    /// Advertised security methods and versions.
    SecurityMethods(profiles::Hishv),
    /// Advertised compression methods and versions.
    CompressionMethods(profiles::Hikpv),
    /// Dialog, communication and initialization administrative operations.
    Misc(misc::Misc),
    /// A status protocol or dialog keepalive operation.
    Status(status::Status),
}

/// A supported segment has a malformed field or layout.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Message framing or synchronization body failed validation.
    #[error(transparent)]
    Envelope(#[from] envelope::EnvelopeError),
    /// Return message failed validation.
    #[error(transparent)]
    Feedback(#[from] feedback::FeedbackError),
    /// Parameter data failed validation.
    #[error(transparent)]
    Parameters(#[from] parameters::ParameterError),
    /// A schema field or outbound header is not representable.
    #[error(transparent)]
    Wire(#[from] WriteError),
    /// An administrative operation failed validation.
    #[error(transparent)]
    Misc(#[from] misc::MiscError),
    /// A status protocol or keepalive body failed validation.
    #[error(transparent)]
    Status(#[from] status::DecodeError),
}

impl Body {
    /// Appends a complete administrative segment using the supplied common header.
    /// Embedded sequence numbers and references must agree with that header.
    pub fn encode(
        &self,
        out: &mut Vec<u8>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), Error> {
        if let Self::Misc(body) = self {
            return Ok(body.write(number, reference, out)?);
        }
        let mut writer = MessageWriter::new(out);
        match self {
            Self::Header(h) if number == 1 && reference.is_none() => h.write_to(&mut writer)?,
            Self::Trailer(t) if number == t.segment_number && reference.is_none() => {
                t.write_to(&mut writer)?
            }
            Self::Synchronization(s)
                if number == s.segment_number && reference == Some(s.reference) =>
            {
                s.write_to(&mut writer)?
            }
            Self::Feedback(f)
                if reference
                    == match f.scope {
                        feedback::Scope::Message => None,
                        feedback::Scope::Segment(n) => Some(n),
                    } =>
            {
                f.encode(&mut writer, number)?
            }
            Self::Parameters(p) => p.encode(&mut writer, number, reference)?,
            Self::SecurityMethods(p) if reference == Some(p.reference) => {
                p.encode(&mut writer, number)?
            }
            Self::CompressionMethods(p) if reference == Some(p.reference) => {
                p.encode(&mut writer, number)?
            }
            Self::Status(s) => s.encode(&mut writer, number, reference)?,
            _ => return Err(Error::Wire(WriteError::InvalidHeader)),
        }
        Ok(())
    }
}

/// Decodes the supported identifier/version pairs, leaving others unclaimed.
pub fn try_decode(segment: &ParsedSegment) -> Result<Option<Body>, Error> {
    Ok(Some(match (segment.seg_type(), segment.version()) {
        ("HNHBK", 3) => Body::Header(segment.try_into()?),
        ("HNHBS", 1) => Body::Trailer(segment.try_into()?),
        ("HISYN", 4) => Body::Synchronization(segment.try_into()?),
        ("HIRMG" | "HIRMS", 2) => Body::Feedback(feedback::Feedback::decode(segment)?),
        ("HIBPA", 3) | ("HIUPA", 4) | ("HIUPD", 6) => {
            Body::Parameters(parameters::ParameterData::decode(segment)?)
        }
        ("HISHV", 3) => Body::SecurityMethods(profiles::Hishv::decode(segment)?),
        ("HIKPV", 1) => Body::CompressionMethods(profiles::Hikpv::decode(segment)?),
        ("HKIDN" | "HIKIM", 2)
        | ("HKVVB" | "HKSYN", 3)
        | ("HKEND", 1)
        | ("HKKOM" | "HIKOM" | "HIKOMS", 4) => Body::Misc(misc::Misc::parse(segment)?),
        ("HKPRO" | "HIPRO" | "HIPROS", 4) | ("HKLIF", 1) => Body::Status(segment.try_into()?),
        _ => return Ok(None),
    }))
}
