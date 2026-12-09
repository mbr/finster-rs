//! Bank requirements for mobile medium management.

use serde::{Deserialize, Serialize};

/// Requirements specific to registering or changing a connection.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Requirements {
    /// Whether an SMS debit account must be supplied.
    pub debit_account_required: bool,
    /// Whether the order must include a contact consent decision.
    pub contact_consent_supported: bool,
}
