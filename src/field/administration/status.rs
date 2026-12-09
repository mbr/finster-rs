//! Status requests, reports and parameters (Formals C.7), and life indicators
//! (C.9). Response header references bind to the current request; a report's
//! body refers to the earlier message whose status was requested.

pub(crate) mod body;

use super::{
    envelope::MessageReference,
    feedback::{FeedbackEntry, Scope},
};
use crate::segments::hi::Hipro4;

impl Hipro4 {
    /// Returns the scope of the historical feedback, not its header binding.
    fn scope(&self) -> Scope {
        self.order.map_or(Scope::Message, Scope::Segment)
    }
}
