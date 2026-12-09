//! Mailbox send parameters (`HIPKSS:1`, Messages C.9.10.7 and D).
//!
//! Both lists are mandatory. The optional repetition padding rule in Formals
//! H.1.2 does not apply. Each list item contains an index and label separated
//! by `;`, so a bare `J` or `N` cannot also be a list item.

pub(crate) mod payload;

use ::serde::Deserialize;

use crate::{field::business::Error, wire::writer::WireText};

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

/// Requires at least one entry on each side of the separating flag.
fn list_size(n: usize) -> Result<(), Error> {
    (1..=99)
        .contains(&n)
        .then_some(())
        .ok_or(Error::Invalid("mailbox choice count"))
}
