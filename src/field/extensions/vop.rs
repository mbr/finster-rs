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
