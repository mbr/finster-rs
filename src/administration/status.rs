//! Status requests, reports and parameters (Formals C.7), and life indicators
//! (C.9). Response header references bind to the current request; a report's
//! body refers to the earlier message whose status was requested.

mod body;

use jiff::civil::{Date, Time};

use super::{
    NumberedPayload,
    envelope::MessageReference,
    feedback::{FeedbackEntry, Scope},
};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// A segment did not match the requested versioned schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("invalid status administration segment: {0}")]
pub struct DecodeError(&'static str);

/// Checks the body layout and rejects binary framing anywhere in these schemas.
fn shape<T: NumberedPayload>(
    s: &ParsedSegment,
    required: usize,
    widths: &[(usize, usize)],
) -> Result<(), DecodeError> {
    if s.reference().is_some() != T::REQUIRES_REFERENCE {
        return Err(DecodeError("reference"));
    }
    for (g, &(min, max)) in widths.iter().enumerate() {
        let Some(deg) = s.deg(g) else {
            if g < required {
                return Err(DecodeError("missing group"));
            }
            continue;
        };
        if !(min..=max).contains(&deg.0.len()) || (0..deg.0.len()).any(|d| s.is_binary(g, d)) {
            return Err(DecodeError("group layout"));
        }
    }
    if s.deg(widths.len()).is_some() {
        return Err(DecodeError("extra group"));
    }
    Ok(())
}

/// Reads a Latin-1 text element with a pre-allocation length check.
fn text(b: &[u8], max: usize) -> Result<String, DecodeError> {
    if b.is_empty() || b.len() > max || b.starts_with(b" ") || b.ends_with(b" ") {
        return Err(DecodeError("text length or padding"));
    }
    let value = b.iter().copied().map(char::from).collect::<String>();
    WireText::an(&value).map_err(|_| DecodeError("text repertoire"))?;
    Ok(value)
}

/// Reads an unsigned decimal field in canonical FinTS notation.
fn number(b: &[u8], min: u16, max: u16) -> Result<u16, DecodeError> {
    if b.len() > 4 || b.len() > 1 && b[0] == b'0' || !b.iter().all(u8::is_ascii_digit) {
        return Err(DecodeError("number"));
    }
    std::str::from_utf8(b)
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v| (min..=max).contains(v))
        .ok_or(DecodeError("number range"))
}

/// Reads the fixed-width digit string used for a date or time.
fn digits(b: &[u8], len: usize) -> Result<&str, DecodeError> {
    if b.len() != len || !b.iter().all(u8::is_ascii_digit) {
        return Err(DecodeError("digits"));
    }
    std::str::from_utf8(b).map_err(|_| DecodeError("digits"))
}

/// Parses an eight-digit civil date.
fn date(b: &[u8]) -> Result<Date, DecodeError> {
    Date::strptime("%Y%m%d", digits(b, 8)?).map_err(|_| DecodeError("date"))
}

/// Parses a six-digit bank-local civil time, without leap-second clamping.
fn time(b: &[u8]) -> Result<Time, DecodeError> {
    let t = digits(b, 6)?;
    if &t[4..] > "59" {
        return Err(DecodeError("time"));
    }
    Time::strptime("%H%M%S", t).map_err(|_| DecodeError("time"))
}

/// Formats a civil date in the four-digit year range.
fn date_bytes(value: Date) -> Result<String, WriteError> {
    if value.year() < 0 {
        return Err(WriteError::InvalidField("date"));
    }
    Ok(format!(
        "{:04}{:02}{:02}",
        value.year(),
        value.month(),
        value.day()
    ))
}

/// Requests status entries within optional date and pagination limits.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "body::Request")]
pub struct Hkpro4 {
    /// Inclusive first date.
    pub from: Option<Date>,
    /// Inclusive last date.
    pub until: Option<Date>,
    /// Maximum entries requested.
    pub max_entries: Option<u16>,
    /// Opaque continuation token returned by the bank.
    pub continuation: Option<String>,
}

/// Reports a single status of a message or order.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "body::Report")]
pub struct Hipro4 {
    /// Original customer message, not the current status request.
    pub original: MessageReference,
    /// Original order segment, absent for whole-message status.
    pub order: Option<u16>,
    /// Bank-local date.
    pub date: Date,
    /// Bank-local time with second resolution.
    pub time: Time,
    /// Feedback including any data element reference and parameters.
    pub feedback: FeedbackEntry,
}
impl Hipro4 {
    /// Returns the scope of the historical feedback, not its header binding.
    fn scope(&self) -> Scope {
        self.order.map_or(Scope::Message, Scope::Segment)
    }
}

/// Signals that the client is still active.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Hklif1;

/// Describes the bank's status request limits.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct Hipros4 {
    /// Job limits advertised for status requests.
    pub parameters: JobParameters,
}

impl NumberedPayload for Hkpro4 {
    const REQUIRES_REFERENCE: bool = false;
}

impl SegmentPayload for Hkpro4 {
    type DecodeError = DecodeError;

    const TYPE: &'static str = "HKPRO";
    const VERSION: u16 = 4;
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.max_entries.is_some_and(|n| !(1..=9999).contains(&n)) {
            return Err(WriteError::InvalidField("max entries"));
        }
        let fields = [
            self.from.map(date_bytes).transpose()?,
            self.until.map(date_bytes).transpose()?,
            self.max_entries.map(|n| n.to_string()),
        ];
        let end = if self.continuation.is_some() {
            3
        } else {
            fields
                .iter()
                .rposition(Option::is_some)
                .map_or(0, |i| i + 1)
        };
        for f in &fields[..end] {
            s.deg().de(f.as_deref().unwrap_or_default().as_bytes());
        }
        if let Some(v) = &self.continuation {
            s.deg().de(WireText::an_required(v, 35, "continuation")?);
        }
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        shape::<Self>(s, 0, &[(0, 1); 4])?;
        let optional = |g| s.de(g, 0).filter(|b| !b.is_empty());
        Ok(Self {
            from: optional(0).map(date).transpose()?,
            until: optional(1).map(date).transpose()?,
            max_entries: optional(2).map(|b| number(b, 1, 9999)).transpose()?,
            continuation: optional(3).map(|b| text(b, 35)).transpose()?,
        })
    }
}

impl NumberedPayload for Hipro4 {
    const REQUIRES_REFERENCE: bool = true;
}

impl SegmentPayload for Hipro4 {
    type DecodeError = DecodeError;

    const TYPE: &'static str = "HIPRO";
    const VERSION: u16 = 4;

    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        if !(1..=9999).contains(&self.original.message_number)
            || self.order.is_some_and(|n| !(1..=999).contains(&n))
            || self.time.subsec_nanosecond() != 0
        {
            return Err(WriteError::InvalidField("status report"));
        }
        s.deg()
            .de(WireText::an_required(
                &self.original.dialog_id,
                30,
                "dialog ID",
            )?)
            .de(self.original.message_number);
        let mut order = s.deg();
        if let Some(n) = self.order {
            order.de(n);
        }
        s.deg().de(date_bytes(self.date)?.as_bytes());
        s.deg().de(format!(
            "{:02}{:02}{:02}",
            self.time.hour(),
            self.time.minute(),
            self.time.second()
        )
        .as_bytes());
        self.feedback.write_group(s, self.scope())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        let field = |g, d| s.de(g, d).ok_or(DecodeError("missing field"));
        let optional = |g| s.de(g, 0).filter(|b| !b.is_empty());
        shape::<Self>(s, 5, &[(2, 2), (0, 1), (1, 1), (1, 1), (3, 13)])?;
        let order = optional(1).map(|b| number(b, 1, 999)).transpose()?;
        let scope = order.map_or(Scope::Message, Scope::Segment);
        Ok(Self {
            original: MessageReference {
                dialog_id: text(field(0, 0)?, 30)?,
                message_number: number(field(0, 1)?, 1, 9999)?,
            },
            order,
            date: date(field(2, 0)?)?,
            time: time(field(3, 0)?)?,
            feedback: FeedbackEntry::read_group(s, 4, scope)
                .map_err(|_| DecodeError("feedback"))?,
        })
    }
}

impl NumberedPayload for Hipros4 {
    const REQUIRES_REFERENCE: bool = true;
}

impl SegmentPayload for Hipros4 {
    type DecodeError = DecodeError;

    const TYPE: &'static str = "HIPROS";
    const VERSION: u16 = 4;

    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        self.parameters.write(s);
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        shape::<Self>(s, 3, &[(1, 1); 3])?;
        Ok(Self {
            parameters: JobParameters::read(s).map_err(|_| DecodeError("job parameters"))?,
        })
    }
}

impl NumberedPayload for Hklif1 {
    const REQUIRES_REFERENCE: bool = false;
}

impl SegmentPayload for Hklif1 {
    type DecodeError = DecodeError;

    const TYPE: &'static str = "HKLIF";
    const VERSION: u16 = 1;
    fn write(&self, _: &mut SegmentWriter) -> Result<(), WriteError> {
        Ok(())
    }

    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        shape::<Self>(s, 0, &[])?;
        Ok(Self)
    }
}
