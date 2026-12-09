//! Positional representations of the bank-local validity timestamp.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
use jiff::civil::{Date, Time};

use super::Expiry;
use crate::{
    serde::value::{Element, Group},
    wire::writer::WriteError,
};

impl Expiry {
    /// Parses the two unescaped text fields of a populated timestamp.
    fn from_fields(date: &str, time: Option<&str>) -> Result<Self, WriteError> {
        let error = WriteError::InvalidField("expiry timestamp");
        let digits = |v: &str, n| v.len() == n && v.bytes().all(|b| b.is_ascii_digit());
        if !digits(date, 8) {
            return Err(error);
        }
        let date = Date::strptime("%Y%m%d", date).map_err(|_| error)?;
        let time = time
            .map(|t| {
                if !digits(t, 6) || t.as_bytes()[4] > b'5' {
                    return Err(error);
                }
                Time::strptime("%H%M%S", t).map_err(|_| error)
            })
            .transpose()?;
        Ok(Self { date, time })
    }

    /// Formats a timestamp without truncating subsecond precision.
    fn fields(&self) -> Result<(String, Option<String>), WriteError> {
        if self.date.year() < 0 || self.time.is_some_and(|t| t.subsec_nanosecond() != 0) {
            return Err(WriteError::InvalidField("expiry timestamp"));
        }
        Ok((
            self.date.strftime("%Y%m%d").to_string(),
            self.time.map(|t| t.strftime("%H%M%S").to_string()),
        ))
    }

    /// Constructs the populated group in a variable-layout payload.
    pub(super) fn to_group(self) -> Result<Group, WriteError> {
        let (date, time) = self.fields()?;
        let mut elements = vec![Element::Text(date)];
        elements.extend(time.map(Element::Text));
        Ok(Group(elements))
    }

    /// Reads a populated group, rejecting binary and surplus fields.
    pub(super) fn from_group(group: &Group) -> Result<Self, WriteError> {
        match group.0.as_slice() {
            [Element::Text(date)] | [Element::Text(date), Element::Omitted] => {
                Self::from_fields(date, None)
            }
            [Element::Text(date), Element::Text(time)] => Self::from_fields(date, Some(time)),
            _ => Err(WriteError::InvalidField("expiry timestamp")),
        }
    }
}

impl Serialize for Expiry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.fields()
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Expiry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (date, time) = <(String, Option<String>)>::deserialize(deserializer)?;
        Self::from_fields(&date, time.as_deref()).map_err(de::Error::custom)
    }
}
