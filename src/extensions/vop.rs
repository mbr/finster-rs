//! Verification of payee segments (FinTS 3.0 Messages VOP, C.10.7).
//!
//! Segment codecs validate local field relationships. Choosing a schema from
//! the bank's parameters, resuming a poll, and binding an execution request
//! to the original payment require context from the surrounding dialog.

use crate::wire::writer::{WireText, WriteError};

mod orders;
pub mod parameters;
pub mod result;

/// Validates a required alphanumeric element against its unescaped length.
fn an(s: &str, max: usize, field: &'static str) -> Result<(), WriteError> {
    WireText::an_required(s, max, field).map(|_| ())
}

/// Requests verification or retrieves the next page of a pending result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkvpp1 {
    /// Supported payment status report descriptors.
    pub report_descriptors: Vec<String>,
    /// Opaque identifier from the previous response, if supplied.
    pub polling_id: Option<Vec<u8>>,
    /// Optional page size when allowed by the bank's parameters.
    pub max_entries: Option<u16>,
    /// Continuation point from the previous response.
    pub continuation: Option<String>,
}

extension_payload!(Hkvpp1, "HKVPP");

/// Confirms the verification result for the accompanying payment order.
#[derive(Clone, Debug, serde::Deserialize, Eq, PartialEq, serde::Serialize)]
pub struct Hkvpa1 {
    /// Identifier from the corresponding bank result.
    #[serde(with = "crate::extensions::binary")]
    pub vop_id: Vec<u8>,
}

extension_payload!(Hkvpa1, "HKVPA");

/// Opts out of verification for an eligible batch payment.
#[derive(Clone, Copy, Debug, serde::Deserialize, Eq, PartialEq, serde::Serialize)]
pub struct Hkvoo1;

extension_payload!(Hkvoo1, "HKVOO");

/// Acknowledges an opt-out request.
#[derive(Clone, Debug, serde::Deserialize, Eq, PartialEq, serde::Serialize)]
pub struct Hivoo1 {
    /// Identifier bound to the original payment order.
    #[serde(with = "crate::extensions::binary")]
    pub vop_id: Vec<u8>,
    /// Bank disclosure for the user authorizing the opt-out.
    #[serde(with = "crate::extensions::OptionalText::<65535>")]
    pub disclosure: Option<String>,
}

extension_payload!(Hivoo1, "HIVOO");
