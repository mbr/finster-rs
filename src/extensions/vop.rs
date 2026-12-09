//! Verification of payee segments (FinTS 3.0 Messages VOP, C.10.7).
//!
//! Segment codecs validate local field relationships. Choosing a schema from
//! the bank's parameters, resuming a poll, and binding an execution request
//! to the original payment require context from the surrounding dialog.

use crate::{
    extensions::{end, latin1, optional_scalar, validated},
    segments::SegmentPayload,
    wire::{
        MAX_BINARY_LENGTH, ParsedSegment, RawDeg,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

mod orders;
pub mod parameters;
pub mod result;

/// Validates a required alphanumeric element against its unescaped length.
fn an<'a>(s: &'a str, max: usize, field: &'static str) -> Result<WireText<'a>, WriteError> {
    WireText::an_required(s, max, field)
}

/// Checks the width and text framing of a required composite group.
fn group(seg: &ParsedSegment, g: usize, min: usize, max: usize) -> Result<&RawDeg, WriteError> {
    seg.deg(g)
        .filter(|group| {
            (min..=max).contains(&group.0.len()) && !(0..group.0.len()).any(|i| seg.is_binary(g, i))
        })
        .ok_or(WriteError::InvalidField("VOP group"))
}

/// Reads an optional text member, recognizing empty placeholders.
fn opt_member(seg: &ParsedSegment, g: usize, i: usize) -> Result<Option<&[u8]>, WriteError> {
    if seg.is_binary(g, i) {
        return Err(WriteError::InvalidField("VOP text"));
    }
    Ok(seg.de(g, i).filter(|value| !value.is_empty()))
}

/// Reads a required text member.
fn member(seg: &ParsedSegment, g: usize, i: usize) -> Result<&[u8], WriteError> {
    opt_member(seg, g, i)?.ok_or(WriteError::InvalidField("VOP text"))
}

/// Reads a canonical FinTS `num` element.
fn number(bytes: &[u8]) -> Result<u32, WriteError> {
    let error = WriteError::InvalidField("VOP number");
    if bytes.is_empty()
        || (bytes.len() > 1 && bytes[0] == b'0')
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(error);
    }
    std::str::from_utf8(bytes)
        .map_err(|_| error)?
        .parse()
        .map_err(|_| error)
}

/// Reads a binary scalar without confusing omitted values with binary framing.
fn binary(seg: &ParsedSegment, g: usize) -> Result<Option<Vec<u8>>, WriteError> {
    let Some(group) = seg.deg(g) else {
        return Ok(None);
    };
    match group.0.as_slice() {
        [] => Ok(None),
        [value] if !value.0.is_empty() && seg.is_binary(g, 0) => Ok(Some(value.0.clone())),
        _ => Err(WriteError::InvalidField("VOP binary")),
    }
}

/// Writes one bank identifier or payload using binary framing.
fn write_binary(seg: &mut SegmentWriter, value: &[u8]) -> Result<(), WriteError> {
    if !(1..=MAX_BINARY_LENGTH).contains(&value.len()) {
        return Err(WriteError::InvalidField("VOP binary"));
    }
    seg.deg().de_binary(value);
    Ok(())
}

/// Requests verification or retrieves the next page of a pending result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hkvpp1 {
    /// Supported payment status report descriptors.
    pub report_descriptors: Vec<String>,
    /// Opaque identifier from the previous response, if supplied.
    pub polling_id: Option<Vec<u8>>,
    /// Optional page size when allowed by the bank's parameters.
    pub max_entries: Option<u16>,
    /// Continuation point from the previous response.
    pub continuation: Option<String>,
}

impl SegmentPayload for Hkvpp1 {
    const TYPE: &'static str = "HKVPP";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if !(1..=99).contains(&self.report_descriptors.len()) {
            return Err(WriteError::InvalidField("report descriptors"));
        }
        let mut reports = seg.deg();
        for report in &self.report_descriptors {
            reports.de(an(report, 256, "report descriptor")?);
        }
        if let Some(id) = &self.polling_id {
            if self.continuation.is_none() {
                return Err(WriteError::InvalidField("polling without continuation"));
            }
            write_binary(seg, id)?;
        } else if self.max_entries.is_some() || self.continuation.is_some() {
            seg.deg();
        }
        if let Some(max) = self.max_entries {
            if !(1..=9999).contains(&max) {
                return Err(WriteError::InvalidField("maximum entries"));
            }
            seg.deg().de(max);
        } else if self.continuation.is_some() {
            seg.deg();
        }
        if let Some(point) = &self.continuation {
            seg.deg().de(an(point, 35, "continuation")?);
        }
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 4)?;
            let reports = group(seg, 0, 1, 99)?;
            Ok(Self {
                report_descriptors: (0..reports.0.len())
                    .map(|i| member(seg, 0, i).map(latin1))
                    .collect::<Result<_, _>>()?,
                polling_id: binary(seg, 1)?,
                max_entries: optional_scalar(seg, 2)?
                    .map(|v| {
                        u16::try_from(number(v)?)
                            .map_err(|_| WriteError::InvalidField("maximum entries"))
                    })
                    .transpose()?,
                continuation: optional_scalar(seg, 3)?.map(latin1),
            })
        })
    }
}

/// Confirms the verification result for the accompanying payment order.
#[derive(Clone, Debug, serde::Deserialize, Eq, PartialEq, serde::Serialize)]
pub struct Hkvpa1 {
    /// Identifier from the corresponding bank result.
    #[serde(with = "crate::extensions::binary")]
    pub vop_id: Vec<u8>,
}

impl SegmentPayload for Hkvpa1 {
    const TYPE: &'static str = "HKVPA";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        write_binary(seg, &self.vop_id)
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 1)?;
            Ok(Self {
                vop_id: binary(seg, 0)?.ok_or(WriteError::InvalidField("VOP ID"))?,
            })
        })
    }
}

/// Opts out of verification for an eligible batch payment.
#[derive(Clone, Copy, Debug, serde::Deserialize, Eq, PartialEq, serde::Serialize)]
pub struct Hkvoo1;

impl SegmentPayload for Hkvoo1 {
    const TYPE: &'static str = "HKVOO";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, _: &mut SegmentWriter) -> Result<(), WriteError> {
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 0)?;
            Ok(Self)
        })
    }
}

/// Acknowledges an opt-out request.
#[derive(Clone, Debug, serde::Deserialize, Eq, PartialEq, serde::Serialize)]
pub struct Hivoo1 {
    /// Identifier bound to the original payment order.
    #[serde(with = "crate::extensions::binary")]
    pub vop_id: Vec<u8>,
    /// Bank disclosure for the user authorizing the opt-out.
    #[serde(with = "crate::extensions::OptionalText::<65535>")]
    pub disclosure: Option<String>,
}

impl SegmentPayload for Hivoo1 {
    const TYPE: &'static str = "HIVOO";
    fn accepts_reference(_: Option<u16>) -> bool {
        true
    }
    const VERSION: u16 = 1;
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        write_binary(seg, &self.vop_id)?;
        if let Some(s) = &self.disclosure {
            seg.deg().de(an(s, 65535, "opt-out disclosure")?);
        }
        Ok(())
    }

    type DecodeError = WriteError;

    fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        validated(seg, || {
            end(seg, 2)?;
            Ok(Self {
                vop_id: binary(seg, 0)?.ok_or(WriteError::InvalidField("VOP ID"))?,
                disclosure: optional_scalar(seg, 1)?.map(latin1),
            })
        })
    }
}
