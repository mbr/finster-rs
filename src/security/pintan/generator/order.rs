//! Positional Serde layout for registration orders.

use jiff::civil::Date;
use sec::Secret;

use super::{Account, Medium, Registration, Version};
use crate::{
    security::SecurityError,
    serde::value::{Body, Element, Group},
    wire::writer::WriteError,
};

/// Encodes an optional scalar without dropping its group position.
fn group(value: Option<impl ToString>) -> Group {
    Group(
        value
            .into_iter()
            .map(|v| Element::Text(v.to_string()))
            .collect(),
    )
}

/// Reads an optional text scalar without accepting binary framing or extra slots.
fn scalar(field: Option<Group>) -> Result<Option<String>, SecurityError> {
    let mut elements = field.unwrap_or_default().0.into_iter();
    match (elements.next(), elements.next()) {
        (None, None) => Ok(None),
        (Some(Element::Text(s)), None) => Ok(Some(s)),
        _ => Err(SecurityError::Field("registration scalar")),
    }
}

/// Reads a canonical decimal of bounded width.
fn number<T: std::str::FromStr>(
    field: Option<Group>,
    width: usize,
) -> Result<Option<T>, SecurityError> {
    scalar(field)?
        .map(|s| {
            if s.len() > width
                || (s.len() > 1 && s.starts_with('0'))
                || !s.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(SecurityError::Field("decimal"));
            }
            s.parse().map_err(|_| SecurityError::Field("decimal"))
        })
        .transpose()
}

/// Reads a compact calendar date.
fn date(field: Option<Group>) -> Result<Option<Date>, SecurityError> {
    scalar(field)?
        .map(|s| {
            if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
                return Err(SecurityError::Field("date"));
            }
            Date::strptime("%Y%m%d", s).map_err(|_| SecurityError::Field("date"))
        })
        .transpose()
}

impl Registration {
    /// Constructs the groups included in this version of the registration.
    pub(in crate::security::pintan) fn to_body(&self, v: Version) -> Result<Body, WriteError> {
        self.validate(v)?;
        let mut fields = vec![
            group(Some(self.medium.code())),
            group(self.card.as_ref()),
            group(self.sequence.as_ref()),
        ];
        if v != Version::V1 {
            fields.push(group(self.card_type));
            fields.push(Group(
                self.account
                    .iter()
                    .flat_map(|a| a.fields(v.account_layout()))
                    .map(|(value, _)| {
                        value.map_or(Element::Omitted, |s| Element::Text(s.to_owned()))
                    })
                    .collect(),
            ));
            for d in [self.valid_from, self.valid_until] {
                fields.push(group(d.map(|d| d.strftime("%Y%m%d").to_string())));
            }
        }
        if v == Version::V3 {
            fields.push(group(self.iccsn));
        }
        fields.extend([
            group(self.list.as_ref()),
            group(self.atc),
            group(self.tan.as_ref().map(Secret::reveal)),
        ]);
        fields.truncate(
            fields
                .iter()
                .rposition(|g| !g.0.is_empty())
                .map_or(0, |i| i + 1),
        );
        Ok(Body(fields))
    }

    /// Reads the versioned optional groups before validating the selected medium.
    pub(in crate::security::pintan) fn from_body(
        body: Body,
        v: Version,
    ) -> Result<Self, SecurityError> {
        let mut fields = body.0.into_iter();
        let medium = match scalar(fields.next())?.as_deref() {
            Some("G") => Medium::Generator,
            Some("L") => Medium::List,
            Some("A") => Medium::All,
            Some("M") => Medium::Mobile,
            Some("S") => Medium::Secoder,
            Some("B") => Medium::Bilateral,
            _ => return Err(SecurityError::Field("medium")),
        };
        let card = scalar(fields.next())?;
        let sequence = scalar(fields.next())?;
        let (card_type, account, valid_from, valid_until) = if v != Version::V1 {
            let card_type = number(fields.next(), 2)?;
            let group = fields.next().unwrap_or_default();
            if group.0.len() > if v == Version::V2 { 4 } else { 6 } {
                return Err(SecurityError::Field("account width"));
            }
            (
                card_type,
                Account::from_elements(&group.0, v.account_layout())?,
                date(fields.next())?,
                date(fields.next())?,
            )
        } else {
            (None, None, None, None)
        };
        let iccsn = if v == Version::V3 {
            number(fields.next(), 19)?
        } else {
            None
        };
        let r = Self {
            medium,
            card,
            sequence,
            card_type,
            account,
            valid_from,
            valid_until,
            iccsn,
            list: scalar(fields.next())?,
            atc: number(fields.next(), 5)?,
            tan: scalar(fields.next())?.map(Secret::new),
        };
        if fields.next().is_some() {
            return Err(SecurityError::Field("group count"));
        }
        r.validate(v)?;
        Ok(r)
    }
}
