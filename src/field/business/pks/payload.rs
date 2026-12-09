//! Serde representation of the variable-width mailbox choice lists.

use std::str::FromStr;

use ::serde::{Serialize, Serializer, ser::Error as _};

use super::{Choice, Error, list_size};
use crate::{
    field::job::{JobParameters, SecurityClass},
    segments::hi::Hipkss1,
    serde::value::{Element, Group},
};

/// Positional job parameters followed by the mailbox choices group.
pub(crate) type Layout = (u16, u8, SecurityClass, Group);

impl Choice {
    /// Formats the validated scalar, leaving escaping to the wire serializer.
    fn element_text(&self) -> Result<String, Error> {
        self.validate()?;
        Ok(format!("{};{}", self.index, self.label))
    }
}

impl Serialize for Choice {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.element_text().map_err(S::Error::custom)?)
    }
}

impl TryFrom<String> for Choice {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        text.parse()
    }
}

impl FromStr for Choice {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let (index, label) = text
            .split_once(';')
            .ok_or(Error::Invalid("mailbox choice"))?;
        let index = match index.as_bytes() {
            [ones @ b'1'..=b'9'] => ones - b'0',
            [tens @ b'1'..=b'9', ones @ b'0'..=b'9'] => (tens - b'0') * 10 + (ones - b'0'),
            _ => return Err(Error::Invalid("mailbox choice index")),
        };
        let choice = Self {
            index,
            label: label.to_owned(),
        };
        choice.validate()?;
        Ok(choice)
    }
}

/// Forms a flag element without conflating it with a flag-like choice label.
fn yes_no(flag: bool) -> Element {
    Element::Text(if flag { "J" } else { "N" }.into())
}

impl Serialize for Hipkss1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut elements = vec![yes_no(self.permits_contact_method)];
        for (flag, list) in [
            (self.structured_text, &self.contact_methods),
            (self.permits_subject_area, &self.subject_areas),
        ] {
            list_size(list.len()).map_err(S::Error::custom)?;
            elements.push(yes_no(flag));
            for choice in list {
                elements.push(Element::Text(
                    choice.element_text().map_err(S::Error::custom)?,
                ));
            }
        }
        let layout: Layout = (
            self.job.max_orders(),
            self.job.min_signatures(),
            self.job.security_class,
            Group(elements),
        );
        layout.serialize(serializer)
    }
}

/// Identifies the list boundary and validates permission flags.
fn flag(element: &Element) -> Result<bool, Error> {
    match element {
        Element::Text(s) if s == "J" => Ok(true),
        Element::Text(s) if s == "N" => Ok(false),
        _ => Err(Error::Invalid("mailbox yes/no flag")),
    }
}

/// Reads one mandatory list, rejecting binary or omitted list entries.
fn choices(elements: &[Element]) -> Result<Vec<Choice>, Error> {
    list_size(elements.len())?;
    elements
        .iter()
        .map(|element| match element {
            Element::Text(s) => s.parse(),
            _ => Err(Error::Invalid("mailbox choice")),
        })
        .collect()
}

impl TryFrom<Layout> for Hipkss1 {
    type Error = Error;

    fn try_from((max, signatures, class, params): Layout) -> Result<Self, Error> {
        let job = JobParameters::new(max, signatures, class)
            .map_err(|_| Error::Invalid("job parameters"))?;
        let [contact, structured, rest @ ..] = params.0.as_slice() else {
            return Err(Error::Invalid("mailbox parameter shape"));
        };
        let at = rest
            .iter()
            .position(|element| flag(element).is_ok())
            .ok_or(Error::Invalid("missing subject permission"))?;
        Ok(Self {
            job,
            permits_contact_method: flag(contact)?,
            structured_text: flag(structured)?,
            contact_methods: choices(&rest[..at])?,
            permits_subject_area: flag(&rest[at])?,
            subject_areas: choices(&rest[at + 1..])?,
        })
    }
}
