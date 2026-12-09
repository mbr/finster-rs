//! Positional Serde schemas for status payloads.

use jiff::civil::{Date, Time};
use serde::{Serialize, Serializer, ser::Error as _};

use super::{FeedbackEntry, MessageReference, Scope};
use crate::{
    segments::{hi::Hipro4, hk::Hkpro4},
    serde::{Error, value::Group},
    wire::writer::WireText,
};

/// Parses an eight-digit civil date.
fn date(text: &str) -> Result<Date, Error> {
    if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Invalid("date"));
    }
    Date::strptime("%Y%m%d", text).map_err(|_| Error::Invalid("date"))
}

/// Parses a six-digit bank-local time, rejecting leap-second clamping.
fn time(text: &str) -> Result<Time, Error> {
    if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_digit()) || &text[4..] > "59" {
        return Err(Error::Invalid("time"));
    }
    Time::strptime("%H%M%S", text).map_err(|_| Error::Invalid("time"))
}

/// Formats a civil date in the four-digit year range.
fn date_text(value: Date) -> Result<String, Error> {
    if value.year() < 0 {
        return Err(Error::Invalid("date"));
    }
    Ok(format!(
        "{:04}{:02}{:02}",
        value.year(),
        value.month(),
        value.day()
    ))
}

/// Positional request fields, including interior omissions before a cursor.
pub(crate) type Request = (Option<String>, Option<String>, Option<u16>, Option<String>);

/// Checks the non-date fields of a request in either direction.
fn check_request(max: Option<u16>, cursor: Option<&str>) -> Result<(), Error> {
    if max.is_some_and(|n| !(1..=9999).contains(&n)) {
        return Err(Error::Invalid("max entries"));
    }
    if let Some(cursor) = cursor {
        WireText::an_required(cursor, 35, "continuation")
            .map_err(|_| Error::Invalid("continuation"))?;
    }
    Ok(())
}

impl TryFrom<Request> for Hkpro4 {
    type Error = Error;

    fn try_from((from, until, max_entries, continuation): Request) -> Result<Self, Self::Error> {
        check_request(max_entries, continuation.as_deref())?;
        Ok(Self {
            from: from.as_deref().map(date).transpose()?,
            until: until.as_deref().map(date).transpose()?,
            max_entries,
            continuation,
        })
    }
}

impl Serialize for Hkpro4 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        check_request(self.max_entries, self.continuation.as_deref()).map_err(S::Error::custom)?;
        (
            self.from
                .map(date_text)
                .transpose()
                .map_err(S::Error::custom)?,
            self.until
                .map(date_text)
                .transpose()
                .map_err(S::Error::custom)?,
            self.max_entries,
            &self.continuation,
        )
            .serialize(serializer)
    }
}

/// Historical report layout, with variable feedback parameters in its last group.
pub(crate) type Report = (MessageReference, Option<u16>, String, String, Group);

/// Checks the optional reference to a historical segment.
fn check_order(order: Option<u16>) -> Result<(), Error> {
    if order.is_some_and(|n| !(1..=999).contains(&n)) {
        return Err(Error::Invalid("historical reference"));
    }
    Ok(())
}

impl TryFrom<Report> for Hipro4 {
    type Error = Error;

    fn try_from((original, order, day, clock, group): Report) -> Result<Self, Self::Error> {
        check_order(order)?;
        let scope = order.map_or(Scope::Message, Scope::Segment);
        Ok(Self {
            original,
            order,
            date: date(&day)?,
            time: time(&clock)?,
            feedback: FeedbackEntry::from_value_group(group, scope)
                .map_err(|_| Error::Invalid("feedback"))?,
        })
    }
}

impl Serialize for Hipro4 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        check_order(self.order).map_err(S::Error::custom)?;
        if self.time.subsec_nanosecond() != 0 {
            return Err(S::Error::custom("fractional status time"));
        }
        (
            &self.original,
            self.order,
            date_text(self.date).map_err(S::Error::custom)?,
            format!(
                "{:02}{:02}{:02}",
                self.time.hour(),
                self.time.minute(),
                self.time.second()
            ),
            self.feedback
                .to_value_group(self.scope())
                .map_err(S::Error::custom)?,
        )
            .serialize(serializer)
    }
}
