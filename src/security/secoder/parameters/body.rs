//! Physical group layouts for variable-length Secoder bank parameter records.

use ::serde::{Serialize, Serializer, ser::Error as _};

use super::{
    AZS_FIRST, Hiazss1, Hiviss1, RULE_LIMIT, check_permission, check_rule, display_indices, field,
};
use crate::{
    field::job::JobParameters,
    security::pins::job,
    serde::value::{Body, Element, Group},
    wire::writer::WriteError,
};

/// Adds the compound parameter group following the three scalar job limits.
fn parameter_body(header: JobParameters, fields: Vec<Element>) -> Body {
    let mut groups = Vec::from(job::encode(header));
    groups.push(Group(fields));
    Body(groups)
}

/// Separates the repeated records from the validated job limits.
fn split_body(mut body: Body) -> Result<(JobParameters, Vec<Element>), WriteError> {
    let group = body.0.pop().ok_or(WriteError::InvalidField("parameters"))?;
    Ok((job::decode(&body.0)?, group.0))
}

/// Extracts one nonempty, unpadded compound text field.
fn record(element: Element, max: usize) -> Result<String, WriteError> {
    let Element::Text(s) = element else {
        return Err(WriteError::InvalidField("Secoder parameter"));
    };
    field(&s, max)?;
    Ok(s)
}

impl Serialize for Hiazss1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.transactions.is_empty() {
            return Err(S::Error::custom("AZS transactions"));
        }
        let mut elements = vec![Element::Text("1".into()), Element::Text("N".into())];
        elements.resize(AZS_FIRST, Element::Omitted);
        for s in &self.transactions {
            check_permission(s).map_err(S::Error::custom)?;
            field(s, 512).map_err(S::Error::custom)?;
            elements.push(Element::Text(s.clone()));
        }
        parameter_body(self.header, elements).serialize(serializer)
    }
}

impl TryFrom<Body> for Hiazss1 {
    type Error = WriteError;

    fn try_from(body: Body) -> Result<Self, Self::Error> {
        let (header, elements) = split_body(body)?;
        let mut fields = elements.into_iter();
        if !matches!(fields.next(), Some(Element::Text(s)) if s == "1")
            || !matches!(fields.next(), Some(Element::Text(s)) if s == "N")
            || !(2..AZS_FIRST).all(|_| fields.next() == Some(Element::Omitted))
            || fields.len() == 0
        {
            return Err(WriteError::InvalidField("AZS parameters"));
        }
        let transactions = fields
            .map(|e| {
                let s = record(e, 512)?;
                check_permission(&s)?;
                Ok(s)
            })
            .collect::<Result<_, WriteError>>()?;
        Ok(Self {
            header,
            transactions,
        })
    }
}

impl Serialize for Hiviss1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.rules.is_empty() {
            return Err(S::Error::custom("Secoder rules"));
        }
        field(&self.display_table, 16384).map_err(S::Error::custom)?;
        let indices = display_indices(&self.display_table).map_err(S::Error::custom)?;
        let mut elements = vec![Element::Text(self.display_table.clone())];
        for rule in &self.rules {
            check_rule(rule, &indices).map_err(S::Error::custom)?;
            field(rule, RULE_LIMIT).map_err(S::Error::custom)?;
            elements.push(Element::Text(rule.clone()));
        }
        parameter_body(self.header, elements).serialize(serializer)
    }
}

impl TryFrom<Body> for Hiviss1 {
    type Error = WriteError;

    fn try_from(body: Body) -> Result<Self, Self::Error> {
        let (header, elements) = split_body(body)?;
        let mut fields = elements.into_iter();
        let display_table = record(
            fields
                .next()
                .ok_or(WriteError::InvalidField("display table"))?,
            16384,
        )?;
        if fields.len() == 0 {
            return Err(WriteError::InvalidField("Secoder rules"));
        }
        let indices = display_indices(&display_table)?;
        let rules = fields
            .map(|e| {
                let s = record(e, RULE_LIMIT)?;
                check_rule(&s, &indices)?;
                Ok(s)
            })
            .collect::<Result<_, WriteError>>()?;
        Ok(Self {
            header,
            display_table,
            rules,
        })
    }
}
