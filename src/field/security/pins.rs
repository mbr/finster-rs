//! PIN/TAN-specific business parameter data (`HIPINS:1`, PIN/TAN B.8.1).

pub(crate) mod job;
mod serde_body;

use crate::wire::writer::{WireText, WriteError};

/// Describes TAN use for a supported order. Runtime exemptions are not inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderRule {
    /// Segment identifier of the order.
    pub segment: String,
    /// Bank's TAN requirement flag for the order.
    pub tan_required: bool,
}

/// Checks that a value can be written without trimming or truncation.
fn field(value: &str, max: usize) -> Result<(), WriteError> {
    if value.trim_matches(' ') != value {
        return Err(WriteError::InvalidField("parameter text"));
    }
    WireText::an_required(value, max, "parameter text").map(|_| ())
}

/// Checks the embedded request identifier without consulting a registry.
fn identifier(value: &str) -> Result<(), WriteError> {
    if !value.starts_with(['B', 'D', 'G', 'H', 'V', 'X']) || value.chars().any(char::is_lowercase) {
        return Err(WriteError::InvalidField("order identifier"));
    }
    field(value, 6)
}
