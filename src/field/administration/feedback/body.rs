//! Positional bodies of message-wide and segment-bound feedback.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::{FeedbackEntry, FeedbackError, FeedbackMessage, Scope};
use crate::{
    segments::hi::{Hirmg2, Hirms2},
    serde::{
        de::WithHeader,
        value::{Body, Element, Group},
    },
};

/// Maps an empty optional position to an explicit wire omission.
fn optional(value: &str) -> Element {
    if value.is_empty() {
        Element::Omitted
    } else {
        Element::Text(value.to_owned())
    }
}

/// Takes the text of one positional field without accepting binary substitution.
fn string(element: Element) -> Result<String, FeedbackError> {
    match element {
        Element::Text(value) => Ok(value),
        Element::Omitted => Ok(String::new()),
        Element::Binary(_) => Err(FeedbackError::Field("return group layout")),
    }
}

impl FeedbackEntry {
    /// Constructs a positional group after validating it in its request scope.
    pub(in crate::field::administration) fn to_value_group(
        &self,
        scope: Scope,
    ) -> Result<Group, FeedbackError> {
        self.validate(scope)?;
        if !self.message.code().starts_with(['0', '3', '9']) {
            return Err(FeedbackError::Field(
                "return code class not defined for FinTS 3",
            ));
        }
        let mut elements = vec![
            Element::Text(self.message.code().to_owned()),
            self.element.as_deref().map_or(Element::Omitted, optional),
            Element::Text(self.message.wire_text().to_owned()),
        ];
        elements.extend(self.parameters.iter().map(|value| optional(value)));
        Ok(Group(elements))
    }

    /// Reads a feedback group, classifying its text before returning the entry.
    pub(in crate::field::administration) fn from_value_group(
        group: Group,
        scope: Scope,
    ) -> Result<Self, FeedbackError> {
        if !(3..=13).contains(&group.0.len()) {
            return Err(FeedbackError::Field("return group layout"));
        }
        let mut fields = group.0.into_iter().map(string);
        let mut required = || {
            fields
                .next()
                .ok_or(FeedbackError::Field("return group layout"))?
        };
        let code = required()?;
        let position = required()?;
        let message = FeedbackMessage::new(code, required()?);
        let mut parameters = fields.collect::<Result<Vec<_>, _>>()?;
        while parameters.last().is_some_and(String::is_empty) {
            parameters.pop();
        }
        let entry = Self {
            message,
            element: (!position.is_empty()).then_some(position),
            parameters,
        };
        entry.validate(scope)?;
        Ok(entry)
    }
}

/// Checks the body repetition limit independently of entry validation.
fn count(entries: usize) -> Result<(), FeedbackError> {
    if (1..=99).contains(&entries) {
        Ok(())
    } else {
        Err(FeedbackError::Field("return group count"))
    }
}

/// Serializes a sequence of entries without introducing another nesting level.
fn serialize<S: Serializer>(
    entries: &[FeedbackEntry],
    scope: Scope,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    count(entries.len()).map_err(ser::Error::custom)?;
    let groups = entries
        .iter()
        .map(|e| e.to_value_group(scope))
        .collect::<Result<_, _>>()
        .map_err(ser::Error::custom)?;
    Body(groups).serialize(serializer)
}

/// Interprets ordered feedback groups using the enclosing segment's scope.
fn entries(body: Body, scope: Scope) -> Result<Vec<FeedbackEntry>, FeedbackError> {
    count(body.0.len())?;
    body.0
        .into_iter()
        .map(|g| FeedbackEntry::from_value_group(g, scope))
        .collect()
}

impl Serialize for Hirmg2 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize(&self.entries, Scope::Message, serializer)
    }
}

impl<'de> Deserialize<'de> for Hirmg2 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self {
            entries: entries(Body::deserialize(deserializer)?, Scope::Message)
                .map_err(de::Error::custom)?,
        })
    }
}

impl<'de> Deserialize<'de> for Hirms2 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let WithHeader {
            reference, body, ..
        } = WithHeader::deserialize(deserializer)?;
        let reference = reference.ok_or_else(|| de::Error::custom(FeedbackError::Reference))?;
        let entries = entries(body, Scope::Segment(reference)).map_err(de::Error::custom)?;
        Ok(Self { reference, entries })
    }
}

impl Serialize for Hirms2 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize(&self.entries, Scope::Segment(self.reference), serializer)
    }
}
