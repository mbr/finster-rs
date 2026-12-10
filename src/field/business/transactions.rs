//! Version-specific business orders and replies from the multibank message spec.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::field::business::sal::Account;

mod fields;
use fields::{Bounded, PeriodFields};

/// The bank's acknowledgement of an order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OrderReceipt {
    /// Bank-assigned identifier, if returned.
    #[serde(with = "Bounded::<99>")]
    pub order_id: Option<String>,
}

/// Order identifiers after a change to an existing order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ChangedOrder {
    /// Identifier valid after the change.
    #[serde(with = "Bounded::<99>")]
    pub order_id: String,
    /// Prior identifier, when reported by the bank.
    #[serde(with = "Bounded::<99>")]
    pub previous_order_id: Option<String>,
}

/// Selection and continuation fields of a paged account inquiry.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct Inquiry {
    /// A customer's account, even for an all-accounts inquiry.
    pub account: Account,
    /// Whether to include other accounts in the result.
    pub all_accounts: bool,
    /// Positive maximum result count, subject to bank parameters.
    #[serde(with = "Bounded::<9999>")]
    pub max_entries: Option<u16>,
    /// Continuation value supplied by the bank.
    #[serde(with = "Bounded::<35>")]
    pub continuation: Option<String>,
}

redacted_debug!(Inquiry, all_accounts, max_entries);

/// Account inquiry with optional start and end dates.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(from = "PeriodFields", into = "PeriodFields")]
pub struct PeriodInquiry {
    /// Account selection and paging controls.
    pub inquiry: Inquiry,
    /// First date of the requested period.
    pub start: Option<Date>,
    /// Last date of the requested period.
    pub end: Option<Date>,
}
