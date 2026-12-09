//! Maps registration and change orders to positional FinTS groups.

use sec::Secret;

use super::order::{Class, Connection, check_phone};
use crate::{
    field::security::{SecurityError, tan::Account},
    serde::value::{Body, Element, Group},
    wire::writer::WireText,
};

/// Builds a scalar text group.
fn scalar(text: &str) -> Group {
    Group(vec![Element::Text(text.to_owned())])
}

/// Validates and normalizes outbound alphanumeric text.
fn field(value: &Secret<String>, max: usize) -> Result<Group, SecurityError> {
    let text = value.reveal();
    WireText::an_required(text, max, "mobile text")?;
    Ok(scalar(text.trim_matches(' ')))
}

/// Encodes a connection, inserting the existing name for change orders.
pub(crate) fn encode(
    connection: &Connection,
    old: Option<&Secret<String>>,
) -> Result<Body, SecurityError> {
    check_phone(connection.class, connection.phone.as_ref())?;
    let mut groups = vec![
        scalar(match connection.class {
            Class::Mobile => "M",
            Class::Bilateral => "B",
        }),
        connection
            .phone
            .as_ref()
            .map(|p| field(p, 35))
            .transpose()?
            .unwrap_or_default(),
    ];
    if let Some(old) = old {
        groups.push(field(old, 32)?);
    }
    groups.push(field(&connection.name, 32)?);
    if let Some(account) = &connection.account {
        groups.push(account.to_group()?);
    } else if connection.contact.is_some() {
        groups.push(Group::default());
    }
    if let Some(contact) = connection.contact {
        groups.push(scalar(if contact { "J" } else { "N" }));
    }
    Ok(Body(groups))
}

/// Takes one required text scalar without losing its physical framing.
fn text(group: Option<Group>, max: usize) -> Result<String, SecurityError> {
    let invalid = SecurityError::Field("mobile text");
    let [Element::Text(s)]: [Element; 1] =
        group.ok_or(invalid)?.0.try_into().map_err(|_| invalid)?
    else {
        return Err(invalid);
    };
    if s.trim_matches(' ') != s {
        return Err(invalid);
    }
    WireText::an_required(&s, max, "mobile text").map_err(|_| invalid)?;
    Ok(s)
}

/// Decodes a connection and, for change orders, the existing name.
pub(crate) fn decode(
    body: Body,
    changed: bool,
) -> Result<(Connection, Option<Secret<String>>), SecurityError> {
    let mut groups = body.0.into_iter();
    let required = 3 + usize::from(changed);
    if !(required..=required + 2).contains(&groups.len()) {
        return Err(SecurityError::Field("group count"));
    }
    let class = match text(groups.next(), 1)?.as_str() {
        "M" => Class::Mobile,
        "B" => Class::Bilateral,
        _ => return Err(SecurityError::Field("medium class")),
    };
    let phone = groups
        .next()
        .filter(|g| !g.0.is_empty())
        .map(|g| text(Some(g), 35).map(Secret::new))
        .transpose()?;
    check_phone(class, phone.as_ref()).map_err(|_| SecurityError::Field("phone"))?;
    let old = changed
        .then(|| text(groups.next(), 32).map(Secret::new))
        .transpose()?;
    let name = Secret::new(text(groups.next(), 32)?);
    let account = groups
        .next()
        .filter(|g| !g.0.is_empty())
        .map(|g| Account::from_group(&g).map(Box::new))
        .transpose()?;
    let contact = match groups.next() {
        None => None,
        Some(g) => Some(match text(Some(g), 1)?.as_str() {
            "J" => true,
            "N" => false,
            _ => return Err(SecurityError::Field("boolean")),
        }),
    };
    Ok((
        Connection {
            class,
            phone,
            name,
            account,
            contact,
        },
        old,
    ))
}
