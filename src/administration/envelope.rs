//! Message boundaries and synchronization replies (FinTS 3.0 Formals B.5 and C.8).
//!
//! These codecs validate single segments. The message layer must compare the
//! declared size and message numbers, check the reply's request reference,
//! and match its synchronization data against the request mode and profile.

use crate::{
    segments::{Segment, hnhbs::Hnhbs},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WireText, WriteError},
    },
};

/// Errors interpreting a parsed administration segment without echoing its data.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum EnvelopeError {
    /// Segment type, version, position, or reference is incorrect.
    #[error("invalid envelope segment header; expected {0}")]
    Header(&'static str),
    /// A data group has the wrong shape, encoding, or value.
    #[error("invalid envelope field: {0}")]
    Field(&'static str),
}

/// Identifies a message within a dialog.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageReference {
    /// Bank-assigned dialog identifier when referring to an init request.
    pub dialog_id: String,
    /// Number of the referenced customer message.
    pub message_number: u16,
}

/// Declares the message size and identity (`HNHBK:3`, Formals B.5.2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageHeader {
    /// Declared size of the complete message in wire bytes.
    pub message_size: u64,
    /// Current dialog identifier.
    pub dialog_id: String,
    /// Number of this message in the dialog.
    pub message_number: u16,
    /// Required for bank messages and absent on customer messages.
    pub reference: Option<MessageReference>,
}

/// Returns a group's fields after checking its arity and text notation.
fn group<'a>(
    seg: &'a ParsedSegment,
    i: usize,
    len: usize,
    name: &'static str,
) -> Result<&'a [crate::wire::RawDe], EnvelopeError> {
    seg.deg(i)
        .filter(|g| g.0.len() == len && !(0..len).any(|j| seg.is_binary(i, j)))
        .map(|g| g.0.as_slice())
        .ok_or(EnvelopeError::Field(name))
}

/// Reads an ungrouped text element.
fn scalar<'a>(
    seg: &'a ParsedSegment,
    i: usize,
    name: &'static str,
) -> Result<&'a [u8], EnvelopeError> {
    Ok(&group(seg, i, 1, name)?[0].0)
}

/// Decodes a Latin-1 FinTS identifier without silently normalizing wire data.
fn id(bytes: &[u8], field: &'static str) -> Result<String, EnvelopeError> {
    if !(1..=30).contains(&bytes.len())
        || bytes.first() == Some(&b' ')
        || bytes.last() == Some(&b' ')
    {
        return Err(EnvelopeError::Field(field));
    }
    let value: String = bytes.iter().copied().map(char::from).collect();
    WireText::an(&value).map_err(|_| EnvelopeError::Field(field))?;
    Ok(value)
}

/// Reads a nonempty string of ASCII digits of bounded length (at most 16).
fn digits(bytes: &[u8], width: usize, field: &'static str) -> Result<u64, EnvelopeError> {
    if !(1..=width).contains(&bytes.len()) || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(EnvelopeError::Field(field));
    }
    Ok(bytes
        .iter()
        .fold(0, |value, b| value * 10 + u64::from(b - b'0')))
}

/// Reads a canonical variable-width FinTS number.
fn number(bytes: &[u8], width: usize, field: &'static str) -> Result<u64, EnvelopeError> {
    if bytes.len() > 1 && bytes[0] == b'0' {
        return Err(EnvelopeError::Field(field));
    }
    digits(bytes, width, field)
}

/// Reads a positive message number of up to four digits.
fn message_number(bytes: &[u8]) -> Result<u16, EnvelopeError> {
    let n = number(bytes, 4, "message_number")? as u16;
    if n == 0 {
        return Err(EnvelopeError::Field("message_number"));
    }
    Ok(n)
}

impl TryFrom<&ParsedSegment> for MessageHeader {
    type Error = EnvelopeError;
    fn try_from(seg: &ParsedSegment) -> Result<Self, Self::Error> {
        if (
            seg.seg_type(),
            seg.version(),
            seg.seg_num(),
            seg.reference(),
        ) != ("HNHBK", 3, 1, None)
        {
            return Err(EnvelopeError::Header("HNHBK:1:3"));
        }
        let size = scalar(seg, 0, "message_size")?;
        if size.len() != 12 {
            return Err(EnvelopeError::Field("message_size"));
        }
        if scalar(seg, 1, "protocol_version")? != b"300" {
            return Err(EnvelopeError::Field("protocol_version"));
        }
        if seg.deg(5).is_some() {
            return Err(EnvelopeError::Field("extra group"));
        }
        let reference = match seg.deg(4) {
            None => None,
            Some(g) if g.0.is_empty() => None,
            Some(_) => {
                let g = group(seg, 4, 2, "reference")?;
                Some(MessageReference {
                    dialog_id: id(&g[0].0, "reference_dialog_id")?,
                    message_number: message_number(&g[1].0)?,
                })
            }
        };
        Ok(Self {
            message_size: digits(size, 12, "message_size")?,
            dialog_id: id(scalar(seg, 2, "dialog_id")?, "dialog_id")?,
            message_number: message_number(scalar(seg, 3, "message_number")?)?,
            reference,
        })
    }
}

/// Checks that a message number fits `num ..4` and is strictly positive.
fn checked_number(n: u16) -> Result<u16, WriteError> {
    if (1..=9999).contains(&n) {
        Ok(n)
    } else {
        Err(WriteError::InvalidField("message_number"))
    }
}

impl MessageHeader {
    /// Emits the declared size without measuring or modifying the enclosing message.
    pub fn write_to(&self, msg: &mut MessageWriter<'_>) -> Result<(), WriteError> {
        if self.message_size > 999_999_999_999 {
            return Err(WriteError::MessageTooLarge);
        }
        msg.append_segment("HNHBK", 1, 3, |seg| {
            seg.deg()
                .de(format!("{:012}", self.message_size).as_bytes());
            seg.deg().de(300u16);
            seg.deg()
                .de(WireText::an_required(&self.dialog_id, 30, "dialog_id")?);
            seg.deg().de(checked_number(self.message_number)?);
            if let Some(reference) = &self.reference {
                seg.deg()
                    .de(WireText::an_required(
                        &reference.dialog_id,
                        30,
                        "reference_dialog_id",
                    )?)
                    .de(checked_number(reference.message_number)?);
            }
            Ok(())
        })
    }
}

/// Repeats the message number at the end of the message (`HNHBS:1`, Formals B.5.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MessageTrailer {
    /// Segment sequence number.
    pub segment_number: u16,
    /// Number declared in the corresponding header.
    pub message_number: u16,
}

impl TryFrom<&ParsedSegment> for MessageTrailer {
    type Error = EnvelopeError;
    fn try_from(seg: &ParsedSegment) -> Result<Self, Self::Error> {
        if (seg.seg_type(), seg.version(), seg.reference()) != ("HNHBS", 1, None) {
            return Err(EnvelopeError::Header("HNHBS v1"));
        }
        if seg.deg(1).is_some() {
            return Err(EnvelopeError::Field("extra group"));
        }
        Ok(Self {
            segment_number: seg.seg_num(),
            message_number: message_number(scalar(seg, 0, "message_number")?)?,
        })
    }
}

impl MessageTrailer {
    /// Emits the message trailer.
    pub fn write_to(&self, msg: &mut MessageWriter<'_>) -> Result<(), WriteError> {
        Segment::new(self.segment_number, Hnhbs::new(self.message_number)).write_to(msg)
    }
}

/// Contains exactly the data associated with one synchronization mode.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SyncData {
    /// Assigned identifier for the customer system (mode 0).
    SystemId(String),
    /// Synchronized message number (mode 1).
    MessageNumber(u16),
    /// Security references for the signing keys (mode 2).
    SecurityReferences {
        /// Signing key's signature ID.
        signing: u64,
        /// Digital signature key's ID for profiles with a separate D key.
        digital: Option<u64>,
    },
}

/// Correlates synchronized data with the requesting `HKSYN` (Formals C.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyncResponse {
    /// Bank segment sequence number.
    pub segment_number: u16,
    /// Segment number of the customer synchronization request.
    pub reference: u16,
    /// Synchronization result.
    pub data: SyncData,
}

impl TryFrom<&ParsedSegment> for SyncResponse {
    type Error = EnvelopeError;
    fn try_from(seg: &ParsedSegment) -> Result<Self, Self::Error> {
        if (seg.seg_type(), seg.version()) != ("HISYN", 4) {
            return Err(EnvelopeError::Header("HISYN v4"));
        }
        let reference = seg
            .reference()
            .ok_or(EnvelopeError::Header("HISYN reference"))?;
        if seg.deg(4).is_some() {
            return Err(EnvelopeError::Field("extra group"));
        }
        let mut fields = [None; 4];
        for (i, field) in fields.iter_mut().enumerate() {
            if seg.deg(i).is_some_and(|group| !group.0.is_empty()) {
                *field = Some(scalar(seg, i, "sync data")?);
            }
        }
        let data = match fields {
            [Some(s), None, None, None] => SyncData::SystemId(id(s, "system_id")?),
            [None, Some(n), None, None] => SyncData::MessageNumber(message_number(n)?),
            [None, None, Some(s), d] => SyncData::SecurityReferences {
                signing: number(s, 16, "signing")?,
                digital: d.map(|n| number(n, 16, "digital")).transpose()?,
            },
            _ => return Err(EnvelopeError::Field("inconsistent synchronization fields")),
        };
        Ok(Self {
            segment_number: seg.seg_num(),
            reference,
            data,
        })
    }
}

impl SyncResponse {
    /// Emits a referenced bank response, preserving positional omissions.
    pub fn write_to(&self, msg: &mut MessageWriter<'_>) -> Result<(), WriteError> {
        match &self.data {
            SyncData::SystemId(s) => {
                let value = WireText::an_required(s, 30, "system_id")?;
                msg.segment_with_reference("HISYN", self.segment_number, 4, self.reference)?
                    .deg()
                    .de(value);
            }
            SyncData::MessageNumber(n) => {
                let value = checked_number(*n)?;
                let mut seg =
                    msg.segment_with_reference("HISYN", self.segment_number, 4, self.reference)?;
                seg.deg();
                seg.deg().de(value);
            }
            SyncData::SecurityReferences { signing, digital } => {
                if *signing >= 10u64.pow(16) || digital.is_some_and(|n| n >= 10u64.pow(16)) {
                    return Err(WriteError::InvalidField("security reference"));
                }
                let mut seg =
                    msg.segment_with_reference("HISYN", self.segment_number, 4, self.reference)?;
                seg.deg();
                seg.deg();
                seg.deg().de(signing.to_string().as_bytes());
                if let Some(n) = digital {
                    seg.deg().de(n.to_string().as_bytes());
                }
            }
        }
        Ok(())
    }
}
