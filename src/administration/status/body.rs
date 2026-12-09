//! Positional Serde schemas for status payloads.

use serde::{Serialize, Serializer, ser::Error as _};

use super::{
    DecodeError, FeedbackEntry, Hipro4, Hkpro4, MessageReference, Scope, WireText, date,
    date_bytes, time,
};
use crate::serde::value::Group;

/// Positional request fields, including interior omissions before a cursor.
pub(super) type Request = (Option<String>, Option<String>, Option<u16>, Option<String>);

/// Checks the non-date fields of a request in either direction.
fn check_request(max: Option<u16>, cursor: Option<&str>) -> Result<(), DecodeError> {
    if max.is_some_and(|n| !(1..=9999).contains(&n)) {
        return Err(DecodeError("max entries"));
    }
    if let Some(cursor) = cursor {
        WireText::an_required(cursor, 35, "continuation")
            .map_err(|_| DecodeError("continuation"))?;
    }
    Ok(())
}

impl TryFrom<Request> for Hkpro4 {
    type Error = DecodeError;

    fn try_from((from, until, max_entries, continuation): Request) -> Result<Self, Self::Error> {
        check_request(max_entries, continuation.as_deref())?;
        let parse = |s: String| date(s.as_bytes());
        Ok(Self {
            from: from.map(parse).transpose()?,
            until: until.map(parse).transpose()?,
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
                .map(date_bytes)
                .transpose()
                .map_err(S::Error::custom)?,
            self.until
                .map(date_bytes)
                .transpose()
                .map_err(S::Error::custom)?,
            self.max_entries,
            &self.continuation,
        )
            .serialize(serializer)
    }
}

/// Historical report layout, with variable feedback parameters in its last group.
pub(super) type Report = (MessageReference, Option<u16>, String, String, Group);

/// Checks the optional reference to a historical segment.
fn check_order(order: Option<u16>) -> Result<(), DecodeError> {
    if order.is_some_and(|n| !(1..=999).contains(&n)) {
        return Err(DecodeError("historical reference"));
    }
    Ok(())
}

impl TryFrom<Report> for Hipro4 {
    type Error = DecodeError;

    fn try_from((original, order, day, clock, group): Report) -> Result<Self, Self::Error> {
        check_order(order)?;
        let scope = order.map_or(Scope::Message, Scope::Segment);
        Ok(Self {
            original,
            order,
            date: date(day.as_bytes())?,
            time: time(clock.as_bytes())?,
            feedback: FeedbackEntry::from_value_group(group, scope)
                .map_err(|_| DecodeError("feedback"))?,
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
            date_bytes(self.date).map_err(S::Error::custom)?,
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
