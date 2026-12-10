//! Serde layouts for variable-length TAN inventories and reader information.

use super::{SecurityError, classes, medium::Medium};
use crate::serde::value::{Body, Element, Group};

/// Maps context-dependent groups to their typed media payload.
pub(crate) trait Layout: Sized {
    /// Constructs the ordered groups of this payload.
    fn to_body(&self) -> Result<Body, SecurityError>;

    /// Checks group boundaries and constructs the typed payload.
    fn from_body(body: Body) -> Result<Self, SecurityError>;
}

/// Validates the version-specific inventory filter.
pub(crate) fn class(version: u16, value: char) -> Result<char, SecurityError> {
    classes(version)
        .contains(value)
        .then_some(value)
        .ok_or(SecurityError::Field("media class"))
}

/// Borrows the only text element of a required scalar group.
fn required(group: &Group) -> Result<&str, SecurityError> {
    match group.0.as_slice() {
        [Element::Text(value)] if !value.is_empty() => Ok(value),
        _ => Err(SecurityError::Field("media scalar")),
    }
}

/// Projects each medium into a separate group after its usage policy.
pub(crate) fn inventory_body(
    version: u16,
    usage: u16,
    entries: &[Medium],
) -> Result<Body, SecurityError> {
    if usage > 2 || entries.len() > 99 {
        return Err(SecurityError::Field("media inventory"));
    }
    let mut groups = Vec::with_capacity(1 + entries.len());
    groups.push(Group(vec![Element::Text(usage.to_string())]));
    for entry in entries {
        groups.push(entry.to_group(version)?);
    }
    Ok(Body(groups))
}

/// Interprets an inventory without losing repeated group boundaries.
pub(crate) fn inventory_entries(
    version: u16,
    body: Body,
) -> Result<(u16, Vec<Medium>), SecurityError> {
    if !(1..=100).contains(&body.0.len()) {
        return Err(SecurityError::Field("media inventory"));
    }
    let mut groups = body.0.into_iter();
    let first = groups.next().ok_or(SecurityError::Field("media usage"))?;
    let usage = match required(&first)? {
        "0" => 0,
        "1" => 1,
        "2" => 2,
        _ => return Err(SecurityError::Field("media usage")),
    };
    let entries = groups
        .map(|g| Medium::from_group(g, version))
        .collect::<Result<Vec<_>, _>>()?;
    if version == 4
        && entries
            .iter()
            .any(|m| m.class == 'G' && m.card_number.is_none())
    {
        tracing::warn!(
            "Nonconforming HITAB:4 inventory: class G requires a card number and card sequence number; accepted a named entry without either (FinTS PIN/TAN, TAN-Medium-Liste v4)"
        );
    }
    Ok((usage, entries))
}
