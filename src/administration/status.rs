//! Status requests, reports and parameters (Formals C.7), and life indicators
//! (C.9). Response header references bind to the current request; a report's
//! body refers to the earlier message whose status was requested.

mod body;

use jiff::civil::{Date, Time};

use super::{
    NumberedPayload,
    envelope::MessageReference,
    feedback::{FeedbackEntry, Scope},
};
use crate::{field::job::JobParameters, segments::SegmentPayload};

/// Requests status entries within optional date and pagination limits.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "body::Request")]
pub struct Hkpro4 {
    /// Inclusive first date.
    pub from: Option<Date>,
    /// Inclusive last date.
    pub until: Option<Date>,
    /// Maximum entries requested.
    pub max_entries: Option<u16>,
    /// Opaque continuation token returned by the bank.
    pub continuation: Option<String>,
}

/// Reports a single status of a message or order.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "body::Report")]
pub struct Hipro4 {
    /// Original customer message, not the current status request.
    pub original: MessageReference,
    /// Original order segment, absent for whole-message status.
    pub order: Option<u16>,
    /// Bank-local date.
    pub date: Date,
    /// Bank-local time with second resolution.
    pub time: Time,
    /// Feedback including any data element reference and parameters.
    pub feedback: FeedbackEntry,
}
impl Hipro4 {
    /// Returns the scope of the historical feedback, not its header binding.
    fn scope(&self) -> Scope {
        self.order.map_or(Scope::Message, Scope::Segment)
    }
}

/// Signals that the client is still active.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Hklif1;

/// Describes the bank's status request limits.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct Hipros4 {
    /// Job limits advertised for status requests.
    pub parameters: JobParameters,
}

impl NumberedPayload for Hkpro4 {}

impl SegmentPayload for Hkpro4 {
    const TYPE: &'static str = "HKPRO";
    const VERSION: u16 = 4;
}

impl NumberedPayload for Hipro4 {}

impl SegmentPayload for Hipro4 {
    const TYPE: &'static str = "HIPRO";
    const VERSION: u16 = 4;
}

impl NumberedPayload for Hipros4 {}

impl SegmentPayload for Hipros4 {
    const TYPE: &'static str = "HIPROS";
    const VERSION: u16 = 4;
}

impl NumberedPayload for Hklif1 {}

impl SegmentPayload for Hklif1 {
    const TYPE: &'static str = "HKLIF";
    const VERSION: u16 = 1;
}
