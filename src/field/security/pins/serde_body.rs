//! Flattened order declarations in the variable-width PIN parameter group.

use serde::{Serialize, Serializer, ser};

use super::{OrderRule, field, identifier, job};
use crate::{
    segments::hi::Hipins1,
    serde::value::{Body, Element, Group},
    wire::writer::WriteError,
};

/// Validates the cross-field constraints of the parameter group.
fn bounds(min: Option<u16>, max: Option<u16>, orders: usize) -> Result<(), WriteError> {
    if orders > 999 || min.zip(max).is_some_and(|(lo, hi)| lo > hi) {
        return Err(WriteError::InvalidField("PIN/TAN parameters"));
    }
    Ok(())
}

impl TryFrom<&Hipins1> for Body {
    type Error = WriteError;

    fn try_from(value: &Hipins1) -> Result<Self, WriteError> {
        bounds(value.min_pin, value.max_pin, value.orders.len())?;
        let mut elements = Vec::new();
        for n in [value.min_pin, value.max_pin, value.max_tan] {
            elements.push(match n {
                Some(n @ 0..=99) => Element::Text(n.to_string()),
                Some(_) => return Err(WriteError::InvalidField("credential length")),
                None => Element::Omitted,
            });
        }
        for label in [&value.user_label, &value.customer_label] {
            elements.push(match label {
                Some(s) => {
                    field(s, 30)?;
                    Element::Text(s.clone())
                }
                None => Element::Omitted,
            });
        }
        for order in &value.orders {
            identifier(&order.segment)?;
            elements.push(Element::Text(order.segment.clone()));
            elements.push(Element::Text(
                if order.tan_required { "J" } else { "N" }.into(),
            ));
        }
        while matches!(elements.last(), Some(Element::Omitted)) {
            elements.pop();
        }
        let mut groups = Vec::from(job::encode(value.header));
        groups.push(Group(elements));
        Ok(Body(groups))
    }
}

impl TryFrom<Body> for Hipins1 {
    type Error = WriteError;

    fn try_from(body: Body) -> Result<Self, WriteError> {
        let [prefix @ .., parameters] = &body.0[..] else {
            return Err(WriteError::InvalidField("group count"));
        };
        let header = job::decode(prefix)?;
        let fields = &parameters.0;
        let optional = |i: usize| match fields.get(i) {
            None | Some(Element::Omitted) => Ok(None),
            Some(Element::Text(v)) => Ok(Some(v.as_str())),
            Some(Element::Binary(_)) => Err(WriteError::InvalidField("parameter text")),
        };
        let length = |i| optional(i)?.map(|s| job::decimal(s, 2)).transpose();
        let label = |i| {
            optional(i)?
                .map(|s| field(s, 30).map(|_| s.to_owned()))
                .transpose()
        };
        let min_pin = length(0)?;
        let max_pin = length(1)?;
        let tail = fields.get(5..).unwrap_or_default();
        bounds(min_pin, max_pin, tail.len().div_ceil(2))?;
        let orders = tail
            .chunks(2)
            .map(|pair| {
                let [Element::Text(segment), Element::Text(flag)] = pair else {
                    return Err(WriteError::InvalidField("order rule"));
                };
                identifier(segment)?;
                let tan_required = match flag.as_str() {
                    "J" => true,
                    "N" => false,
                    _ => return Err(WriteError::InvalidField("TAN required")),
                };
                Ok(OrderRule {
                    segment: segment.clone(),
                    tan_required,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            header,
            min_pin,
            max_pin,
            max_tan: length(2)?,
            user_label: label(3)?,
            customer_label: label(4)?,
            orders,
        })
    }
}

impl Serialize for Hipins1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Body::try_from(self)
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }
}
