//! Status requests, reports and parameters (Formals C.7), and life indicators
//! (C.9). Response header references bind to the current request; a report's
//! body refers to the earlier message whose status was requested.

use jiff::civil::{Date, Time};

use super::{
    envelope::MessageReference,
    feedback::{FeedbackEntry, Scope},
};
use crate::{
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WireText, WriteError},
    },
};

/// A segment did not match the requested versioned schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("invalid status administration segment: {0}")]
pub struct DecodeError(&'static str);

/// Checks the body layout and rejects binary framing anywhere in these schemas.
fn shape(s: &ParsedSegment, required: usize, widths: &[(usize, usize)]) -> Result<(), DecodeError> {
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
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Hkpro {
    /// Inclusive first date.
    pub from: Option<Date>,
    /// Inclusive last date.
    pub until: Option<Date>,
    /// Maximum entries requested.
    pub max_entries: Option<u16>,
    /// Opaque continuation token returned by the bank.
    pub continuation: Option<String>,
}

impl SegmentPayload for Hkpro {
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
}

/// Reports a single status of a message or order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hipro {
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
impl Hipro {
    /// Returns the scope of the historical feedback, not its header binding.
    fn scope(&self) -> Scope {
        self.order.map_or(Scope::Message, Scope::Segment)
    }

    /// Writes the report body after validating the historical message reference.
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
}

/// Bank parameters for status requests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hipros {
    /// Maximum orders per message.
    pub max_orders: u16,
    /// Minimum number of signatures.
    pub min_signatures: u16,
    /// Required security class.
    pub security_class: u16,
}
impl Hipros {
    /// Writes the general business parameters; there is no job-specific group.
    fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
        if self.max_orders > 999 || self.min_signatures > 3 || self.security_class > 4 {
            return Err(WriteError::InvalidField("status parameters"));
        }
        for n in [self.max_orders, self.min_signatures, self.security_class] {
            s.deg().de(n);
        }
        Ok(())
    }
}

/// Signals that the client is still active.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Hklif;
impl SegmentPayload for Hklif {
    const TYPE: &'static str = "HKLIF";
    const VERSION: u16 = 1;
    fn write(&self, _: &mut SegmentWriter) -> Result<(), WriteError> {
        Ok(())
    }
}

/// A version-checked status or life-indicator segment body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Status {
    /// Customer status request.
    Hkpro(Hkpro),
    /// Bank report referencing a status request.
    Hipro(Hipro),
    /// Bank parameters referencing processing preparation.
    Hipros(Hipros),
    /// Customer life indicator.
    Hklif(Hklif),
}

impl TryFrom<&ParsedSegment> for Status {
    type Error = DecodeError;
    fn try_from(s: &ParsedSegment) -> Result<Self, Self::Error> {
        let field = |g, d| s.de(g, d).ok_or(DecodeError("missing field"));
        let optional = |g| s.de(g, 0).filter(|b| !b.is_empty());
        match (s.seg_type(), s.version(), s.reference()) {
            ("HKPRO", 4, None) => {
                shape(s, 0, &[(0, 1); 4])?;
                Ok(Self::Hkpro(Hkpro {
                    from: optional(0).map(date).transpose()?,
                    until: optional(1).map(date).transpose()?,
                    max_entries: optional(2).map(|b| number(b, 1, 9999)).transpose()?,
                    continuation: optional(3).map(|b| text(b, 35)).transpose()?,
                }))
            }
            ("HIPRO", 4, Some(_)) => {
                shape(s, 5, &[(2, 2), (0, 1), (1, 1), (1, 1), (3, 13)])?;
                let order = optional(1).map(|b| number(b, 1, 999)).transpose()?;
                let scope = order.map_or(Scope::Message, Scope::Segment);
                Ok(Self::Hipro(Hipro {
                    original: MessageReference {
                        dialog_id: text(field(0, 0)?, 30)?,
                        message_number: number(field(0, 1)?, 1, 9999)?,
                    },
                    order,
                    date: date(field(2, 0)?)?,
                    time: time(field(3, 0)?)?,
                    feedback: FeedbackEntry::read_group(s, 4, scope)
                        .map_err(|_| DecodeError("feedback"))?,
                }))
            }
            ("HIPROS", 4, Some(_)) => {
                shape(s, 3, &[(1, 1); 3])?;
                Ok(Self::Hipros(Hipros {
                    max_orders: number(field(0, 0)?, 0, 999)?,
                    min_signatures: number(field(1, 0)?, 0, 3)?,
                    security_class: number(field(2, 0)?, 0, 4)?,
                }))
            }
            ("HKLIF", 1, None) => {
                shape(s, 0, &[])?;
                Ok(Self::Hklif(Hklif))
            }
            _ => Err(DecodeError("identifier, version, or reference")),
        }
    }
}
impl Status {
    /// Writes the segment atomically. Bank responses must reference the
    /// customer request or preparation segment; customer segments must not.
    pub fn encode(
        &self,
        writer: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<(), WriteError> {
        match (self, reference) {
            (Self::Hkpro(v), None) => {
                writer.append_segment(Hkpro::TYPE, number, Hkpro::VERSION, |s| v.write(s))
            }
            (Self::Hklif(v), None) => {
                writer.append_segment(Hklif::TYPE, number, Hklif::VERSION, |s| v.write(s))
            }
            (Self::Hipro(v), Some(_)) => {
                writer.append_with_reference("HIPRO", number, 4, reference, |s| v.write(s))
            }
            (Self::Hipros(v), Some(_)) => {
                writer.append_with_reference("HIPROS", number, 4, reference, |s| v.write(s))
            }
            _ => Err(WriteError::InvalidHeader),
        }
    }
}
