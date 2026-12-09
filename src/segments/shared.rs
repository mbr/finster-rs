//! Shared field validation for security payloads.

use crate::wire::writer::{WireText, WriteError};

/// Validates the mandatory nonzero control reference shared by header and footer.
pub(crate) fn control_reference(text: &str) -> Result<WireText<'_>, WriteError> {
    if text.trim_matches(' ') == "0" {
        return Err(WriteError::InvalidField("security control reference"));
    }
    WireText::an_required(text, 14, "security control reference")
}
