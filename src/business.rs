//! Typed codecs for FinTS business operations. Dispatch uses the exact
//! segment identifier and version, never a nearest-version fallback.
//!
//! Use [`crate::parse_message`] for received bytes: constructing a
//! [`ParsedSegment`] from raw groups discards binary framing information.
//! Segment-level validation does not replace negotiation against bank and
//! customer parameters or checks that need the enclosing dialog.

pub mod baz;
pub mod binary;
pub mod eue;
pub mod frd;
mod institution;
pub mod kif;
pub mod pks;
pub mod sal;
pub mod settings;
pub mod transactions;

use thiserror::Error;

use crate::wire::ParsedSegment;

/// A business operation whose complete body layout is known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Business {
    /// A balance enquiry, answer, or bank parameter record.
    Balance(sal::Sal),
    /// A bank response carrying statement documents.
    Statements(binary::Binary),
    /// Bank parameters for a turnover request.
    TurnoverSettings(settings::Settings),
    /// A transaction-specific request or answer.
    Transaction(transactions::Transactions),
    /// Bank parameters for sending a mailbox conversation.
    MailboxSettings(pks::Body),
    /// Bank parameters for euro express transfers.
    ExpressTransferSettings(eue::Body),
    /// Customer enquiry about tax exemption orders.
    TaxExemptionInquiry(frd::Body),
    /// Bank report on a payment file awaiting release.
    PaymentFile(Box<baz::Body>),
    /// Bank account information report.
    AccountInformation(Box<kif::Body>),
}

/// Selects statically registered codecs without trying candidate layouts.
struct Codec {
    /// Exact identifiers and versions handled by the decoder.
    layouts: &'static [(&'static str, u16)],
    /// Enforces the complete schema for a matching header.
    decode: fn(&ParsedSegment) -> Result<Business, Error>,
}

/// Registers body constructors alongside the same tables used for discovery.
const CODECS: &[Codec] = &[
    Codec {
        layouts: sal::LAYOUTS,
        decode: |s| sal::Sal::decode(s).map(Business::Balance),
    },
    Codec {
        layouts: binary::LAYOUTS,
        decode: |s| binary::Binary::decode(s).map(Business::Statements),
    },
    Codec {
        layouts: settings::LAYOUTS,
        decode: |s| settings::Settings::decode(s).map(Business::TurnoverSettings),
    },
    Codec {
        layouts: transactions::LAYOUTS,
        decode: |s| transactions::Transactions::decode(s).map(Business::Transaction),
    },
    Codec {
        layouts: baz::LAYOUTS,
        decode: |s| {
            baz::Body::decode(s)
                .map(Box::new)
                .map(Business::PaymentFile)
        },
    },
    Codec {
        layouts: kif::LAYOUTS,
        decode: |s| {
            kif::Body::decode(s)
                .map(Box::new)
                .map(Business::AccountInformation)
        },
    },
    Codec {
        layouts: eue::LAYOUTS,
        decode: |s| eue::Body::decode(s).map(Business::ExpressTransferSettings),
    },
    Codec {
        layouts: frd::LAYOUTS,
        decode: |s| frd::Body::decode(s).map(Business::TaxExemptionInquiry),
    },
    Codec {
        layouts: pks::LAYOUTS,
        decode: |s| pks::Body::decode(s).map(Business::MailboxSettings),
    },
];

/// Lists exact codec registrations, not merely identifiers seen in a table.
pub fn supported_layouts() -> impl Iterator<Item = (&'static str, u16)> {
    CODECS.iter().flat_map(|c| c.layouts.iter().copied())
}

/// Selects a codec before inspecting fields. Returns `None` for an unregistered
/// pair and an error for a malformed instance of a registered layout.
pub fn try_decode(seg: &ParsedSegment) -> Result<Option<Business>, Error> {
    let key = (seg.seg_type(), seg.version());
    CODECS
        .iter()
        .find(|c| c.layouts.contains(&key))
        .map(|c| (c.decode)(seg))
        .transpose()
}

impl Business {
    /// Decodes a registered layout, rejecting unsupported identifiers or versions.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        try_decode(seg)?.ok_or(Error::Unsupported)
    }

    /// Encodes one complete segment, preserving binary framing where required.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        let raw = match self {
            Self::Balance(body) => body.encode(number, reference)?,
            Self::Statements(body) => return body.encode(number, reference),
            Self::TurnoverSettings(body) => body.encode(number, reference)?,
            Self::Transaction(body) => body.encode(number, reference)?,
            Self::MailboxSettings(body) => return body.encode(number, reference),
            Self::ExpressTransferSettings(body) => return body.encode(number, reference),
            Self::TaxExemptionInquiry(body) => return body.encode(number, reference),
            Self::PaymentFile(body) => return body.encode(number, reference),
            Self::AccountInformation(body) => return body.encode(number, reference),
        };
        let mut bytes = Vec::new();
        raw.write(&mut bytes);
        Ok(bytes)
    }
}

/// Describes a failure to select or apply a business segment layout.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum Error {
    /// No verified codec is registered for this identifier and version.
    #[error("unsupported business segment layout")]
    Unsupported,
    /// The segment violates the selected layout.
    #[error("invalid business segment: {0}")]
    Invalid(&'static str),
    /// A shared FinTS field is malformed.
    #[error(transparent)]
    Field(#[from] crate::field::Error),
}

/// Checks numbering and reference presence for the registered layouts.
/// Each registered bank segment names a customer reference in its table;
/// none of the registered customer requests does. Correlating the reference
/// with a particular request requires the enclosing dialog.
fn check_header(id: &str, number: u16, reference: Option<u16>) -> Result<(), Error> {
    if !(1..=999).contains(&number) || reference.is_some_and(|n| !(1..=999).contains(&n)) {
        return Err(Error::Invalid("segment number or reference out of range"));
    }
    if reference.is_some() != id.starts_with("HI") {
        return Err(Error::Invalid("incorrect segment reference presence"));
    }
    Ok(())
}

/// Rejects binary framing in a layout consisting entirely of text DEs.
fn reject_binary(seg: &ParsedSegment) -> Result<(), Error> {
    let mut i = 0;
    while let Some(group) = seg.deg(i) {
        if (0..group.0.len()).any(|j| seg.is_binary(i, j)) {
            return Err(Error::Invalid("unexpected binary data element"));
        }
        i += 1;
    }
    Ok(())
}
