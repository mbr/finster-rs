//! PIN/TAN-specific business parameter data (`HIPINS:1`, PIN/TAN B.8.1).

pub(crate) mod job;
mod serde_body;

use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::writer::{WireText, WriteError},
};

/// Describes TAN use for a supported order. Runtime exemptions are not inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderRule {
    /// Segment identifier of the order.
    pub segment: String,
    /// Bank's TAN requirement flag for the order.
    pub tan_required: bool,
}

/// Bank-supplied length hints, field labels and order rules, not credentials.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hipins1 {
    /// Generic business parameter prefix.
    pub header: JobParameters,
    /// Minimum PIN length if advertised.
    pub min_pin: Option<u16>,
    /// Maximum PIN length if advertised.
    pub max_pin: Option<u16>,
    /// Maximum TAN length if advertised.
    pub max_tan: Option<u16>,
    /// Bank's label for the user identifier.
    pub user_label: Option<String>,
    /// Bank's label for the customer identifier.
    pub customer_label: Option<String>,
    /// Ordered business transaction declarations.
    pub orders: Vec<OrderRule>,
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

impl SegmentPayload for Hipins1 {
    const TYPE: &'static str = "HIPINS";
    const VERSION: u16 = 1;
}
