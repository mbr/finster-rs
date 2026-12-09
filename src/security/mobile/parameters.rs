//! Bank requirements for mobile medium management.

use serde::{Deserialize, Serialize};

use super::{flag, yes_no};
use crate::{
    security::{SecurityError, shape},
    wire::{ParsedSegment, writer::SegmentWriter},
};

/// Requirements specific to registering or changing a connection.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Requirements {
    /// Whether an SMS debit account must be supplied.
    pub debit_account_required: bool,
    /// Whether the order must include a contact consent decision.
    pub contact_consent_supported: bool,
}

impl Requirements {
    /// Reads the flags following the common parameter prefix.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        shape(s, 3, 2, 2)?;
        Ok(Self {
            debit_account_required: flag(s, 3, 0)?,
            contact_consent_supported: flag(s, 3, 1)?,
        })
    }

    /// Appends the flags as a single group.
    pub(super) fn write(self, s: &mut SegmentWriter<'_>) {
        s.deg()
            .de(yes_no(self.debit_account_required))
            .de(yes_no(self.contact_consent_supported));
    }
}
