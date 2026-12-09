//! Mailbox send parameters (`HIPKSS:1`, Messages C.9.10.7 and D).
//!
//! Both lists are mandatory. The optional repetition padding rule in Formals
//! H.1.2 does not apply. Each list item contains an index and label separated
//! by `;`, so a bare `J` or `N` cannot also be a list item.

mod payload;

use ::serde::Deserialize;

use crate::{
    business::Error, field::job::JobParameters, segments::SegmentPayload, wire::writer::WireText,
};

/// A bank-defined contact method or subject area.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub struct Choice {
    /// Bank-assigned index from 1 through 99.
    pub index: u8,
    /// Display name, in at most twenty Latin-1 characters.
    pub label: String,
}

impl Choice {
    /// Checks the index and designation from the contact and subject DEGs.
    fn validate(&self) -> Result<(), Error> {
        if !(1..=99).contains(&self.index)
            || !(1..=20).contains(&self.label.chars().count())
            || self.label.trim_matches(' ') != self.label
            || WireText::an(&self.label).is_err()
        {
            return Err(Error::Invalid("mailbox choice"));
        }
        Ok(())
    }
}

/// Bank parameters for sending a mailbox message.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "payload::Layout")]
pub struct Hipkss1 {
    /// Per-job bank parameters.
    pub job: JobParameters,
    /// Whether a contact method may be specified.
    pub permits_contact_method: bool,
    /// Whether formatting controls may be used in the conversation text.
    pub structured_text: bool,
    /// Contact methods advertised by the bank.
    pub contact_methods: Vec<Choice>,
    /// Whether a subject area may be specified.
    pub permits_subject_area: bool,
    /// Subject areas advertised by the bank.
    pub subject_areas: Vec<Choice>,
}

impl SegmentPayload for Hipkss1 {
    const TYPE: &'static str = "HIPKSS";
    const VERSION: u16 = 1;
}

/// Requires at least one entry on each side of the separating flag.
fn list_size(n: usize) -> Result<(), Error> {
    (1..=99)
        .contains(&n)
        .then_some(())
        .ok_or(Error::Invalid("mailbox choice count"))
}
