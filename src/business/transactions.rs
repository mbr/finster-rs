//! Version-specific business orders and replies from the multibank message spec.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::{business::sal::Account, segments::SegmentPayload};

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
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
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

/// Binds each verified identifier/version pair to exactly one body type.
macro_rules! layouts {
    ($($variant:ident($body:ident) = ($code:literal, $version:literal);)+) => {
        $(
            #[doc = concat!("`", $code, "` segment, version ", $version, ".")]
            #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
            #[serde(transparent)]
            pub struct $variant(#[doc = "Transaction fields."] pub $body);

            impl SegmentPayload for $variant {
                const TYPE: &'static str = $code;
                const VERSION: u16 = $version;
            }
        )+
    };
}

layouts! {
    Hkkaz7(PeriodInquiry) = ("HKKAZ", 7);
    Hkuta1(PeriodInquiry) = ("HKUTA", 1);
    Hkuta2(PeriodInquiry) = ("HKUTA", 2);
    Hkkan7(Inquiry) = ("HKKAN", 7);
    Hkkif3(Inquiry) = ("HKKIF", 3);
    Hkkif4(Inquiry) = ("HKKIF", 4);
    Hkkif5(Inquiry) = ("HKKIF", 5);
    Hkkif6(Inquiry) = ("HKKIF", 6);
    Hkkif7(Inquiry) = ("HKKIF", 7);
    Hippe1(OrderReceipt) = ("HIPPE", 1);
    Hicse1(OrderReceipt) = ("HICSE", 1);
    Hicve1(OrderReceipt) = ("HICVE", 1);
    Hidse1(OrderReceipt) = ("HIDSE", 1);
    Hidse2(OrderReceipt) = ("HIDSE", 2);
    Hidsc1(OrderReceipt) = ("HIDSC", 1);
    Hibse1(OrderReceipt) = ("HIBSE", 1);
    Hibse2(OrderReceipt) = ("HIBSE", 2);
    Hidde1(OrderReceipt) = ("HIDDE", 1);
    Hicme1(OrderReceipt) = ("HICME", 1);
    Hidme1(OrderReceipt) = ("HIDME", 1);
    Hidme2(OrderReceipt) = ("HIDME", 2);
    Hidmc1(OrderReceipt) = ("HIDMC", 1);
    Hibme1(OrderReceipt) = ("HIBME", 1);
    Hibme2(OrderReceipt) = ("HIBME", 2);
    Hicsa1(ChangedOrder) = ("HICSA", 1);
    Hicdn1(ChangedOrder) = ("HICDN", 1);
    Hicdu1(ChangedOrder) = ("HICDU", 1);
    Hidsa1(ChangedOrder) = ("HIDSA", 1);
    Hibsa1(ChangedOrder) = ("HIBSA", 1);
    Hiddn1(ChangedOrder) = ("HIDDN", 1);
    Hiddu1(ChangedOrder) = ("HIDDU", 1);
}
