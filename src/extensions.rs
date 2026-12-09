//! FinTS 3.0 verification-of-payee and push-registration segment bodies.
//!
//! Use [`ParsedSegment::decode_as`] to read a concrete payload. Encode it
//! with [`crate::segments::Segment`] or a referenced bank response header.
//!
//! The 4.1 *Messages - Finanzdatenformate* volume (sections A-C) describes
//! embedded DTAUS, DTAZV and SWIFT MT records, not additional 3.0 segments.

use jiff::civil::{Date, Time};

use crate::{
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{DegWriter, MessageWriter, WriteError},
    },
};

mod binary;
mod expiry;
mod fields;
use binary::{Binary, BinaryRef};
use fields::{Bounded, Bpd, OptionalText, PageSize};
pub mod push;
pub mod vop;

/// Rejects padded wire text and applies the concrete writer's value constraints.
fn validated<T: SegmentPayload>(
    seg: &ParsedSegment,
    read: impl FnOnce() -> Result<T, WriteError>,
) -> Result<T, WriteError> {
    let mut group_index = 0;
    while let Some(group) = seg.deg(group_index) {
        for (index, de) in group.0.iter().enumerate() {
            if (de.0.first() == Some(&b' ') || de.0.last() == Some(&b' '))
                && !seg.is_binary(group_index, index)
            {
                return Err(WriteError::InvalidField("padded text"));
            }
        }
        group_index += 1;
    }
    let payload = read()?;
    let mut scratch = Vec::new();
    MessageWriter::new(&mut scratch).append_with_reference(
        T::TYPE,
        seg.seg_num(),
        T::VERSION,
        seg.reference(),
        |out| payload.write(out),
    )?;
    Ok(payload)
}

/// A bank-local validity deadline in FinTS `tsp` format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Expiry {
    /// Date on which the identifier expires.
    pub date: Date,
    /// Local time when the bank provides a more precise deadline.
    pub time: Option<Time>,
}

impl Expiry {
    /// Decodes a date and optional time, retaining a missing time as such.
    fn read(seg: &ParsedSegment, index: usize) -> Result<Option<Self>, WriteError> {
        let error = WriteError::InvalidField("expiry timestamp");
        let Some(group) = seg.deg(index) else {
            return Ok(None);
        };
        if group.0.is_empty() {
            return Ok(None);
        }
        if group.0.len() > 2 || seg.is_binary(index, 0) || seg.is_binary(index, 1) {
            return Err(error);
        }
        Self::from_fields(&group.0[0].0, seg.de(index, 1).filter(|v| !v.is_empty())).map(Some)
    }

    /// Parses the two unescaped text fields of a populated timestamp.
    fn from_fields(d: &[u8], time: Option<&[u8]>) -> Result<Self, WriteError> {
        let error = WriteError::InvalidField("expiry timestamp");
        let digits = |v: &[u8], n| v.len() == n && v.iter().all(u8::is_ascii_digit);
        if !digits(d, 8) {
            return Err(error);
        }
        let date = Date::strptime("%Y%m%d", d).map_err(|_| error)?;
        let time = time
            .map(|t| {
                if !digits(t, 6) || t[4] > b'5' {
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

    /// Writes the populated timestamp fields.
    fn write(&self, out: &mut DegWriter) -> Result<(), WriteError> {
        let (date, time) = self.fields()?;
        out.de(date.as_bytes());
        if let Some(time) = time {
            out.de(time.as_bytes());
        }
        Ok(())
    }
}

/// Reads a required scalar text group without losing the binary/text distinction.
fn scalar(seg: &ParsedSegment, index: usize) -> Result<&[u8], WriteError> {
    optional_scalar(seg, index)?.ok_or(WriteError::InvalidField("missing scalar"))
}

/// Reads an omitted or populated scalar text group, rejecting composites.
fn optional_scalar(seg: &ParsedSegment, index: usize) -> Result<Option<&[u8]>, WriteError> {
    match seg.deg(index).map(|g| g.0.as_slice()) {
        None | Some([]) => Ok(None),
        Some([value]) if !seg.is_binary(index, 0) && !value.0.is_empty() => Ok(Some(&value.0)),
        _ => Err(WriteError::InvalidField("scalar text element")),
    }
}

/// Maps ISO-8859-1 bytes one-to-one to Unicode.
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

/// Rejects trailing groups beyond a segment's schema.
fn end(seg: &ParsedSegment, max_groups: usize) -> Result<(), WriteError> {
    if seg.deg(max_groups).is_some() {
        return Err(WriteError::InvalidField("unexpected group"));
    }
    Ok(())
}
