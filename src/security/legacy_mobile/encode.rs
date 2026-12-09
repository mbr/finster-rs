//! Field writers for archived mobile management orders.

use sec::Secret;

use super::{Action, Target, phone_valid};
use crate::wire::writer::{SegmentWriter, WireText, WriteError};

/// Writes a required text group without normalizing secret values.
pub(super) fn field(
    s: &mut SegmentWriter<'_>,
    value: &Secret<String>,
    max: usize,
) -> Result<(), WriteError> {
    let v = value.reveal();
    if v.trim_matches(' ') != v {
        return Err(WriteError::InvalidField("mobile text"));
    }
    s.deg().de(WireText::an_required(v, max, "mobile text")?);
    Ok(())
}

/// Encodes a national phone number.
pub(super) fn phone(s: &mut SegmentWriter<'_>, p: &Secret<String>) -> Result<(), WriteError> {
    if !phone_valid(p.reveal()) {
        return Err(WriteError::InvalidField("phone"));
    }
    field(s, p, 35)
}

/// Returns the wire representation of a FinTS boolean.
pub(super) fn flag(value: bool) -> &'static [u8] {
    if value { b"J" } else { b"N" }
}

/// Writes the category and its conditional identification fields.
pub(super) fn removal(
    s: &mut SegmentWriter<'_>,
    target: &Target,
    action: Action,
) -> Result<(), WriteError> {
    match target {
        Target::List(id) => {
            s.deg().de(b"L".as_slice());
            field(s, id, 20)?;
            s.deg();
        }
        Target::Mobile(name) => {
            s.deg().de(b"M".as_slice());
            s.deg();
            field(s, name, 32)?;
        }
        Target::Generator => {
            s.deg().de(b"G".as_slice());
            s.deg();
            s.deg();
        }
    }
    s.deg().de(match action {
        Action::Delete => b"L",
        Action::Deactivate => b"D",
    }
    .as_slice());
    Ok(())
}
