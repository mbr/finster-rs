//! Message and segment feedback (Formals B.7.2, B.7.3 and dictionary R).

mod body;

use std::fmt;

use sec::Secret;

use crate::{
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, SegmentWriter, WireText, WriteError},
    },
};

/// Identifies what the bank is responding to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scope {
    /// Applies to the entire customer message.
    Message,
    /// Applies to the customer segment with this number.
    Segment(u16),
}

/// A return code and its text, classified together so a push password cannot
/// become ordinary display text. FinTS push authentication uses the text of
/// code `3090` as the password (Echtzeitbenachrichtigungen, WebSocket login).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedbackMessage {
    /// Original code including leading zeroes.
    code: String,
    /// Meaning of the text field for this code.
    value: ReturnText,
}

/// Separates diagnostic prose from authentication material on receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
enum ReturnText {
    /// Displayable text from the bank.
    Message(String),
    /// One-time credential rather than a message for the user.
    PushToken(Secret<String>),
}

impl FeedbackMessage {
    /// Classifies the text before it enters any printable response object.
    pub fn new(code: String, text: String) -> Self {
        let value = if code == "3090" {
            ReturnText::PushToken(Secret::new(text))
        } else {
            ReturnText::Message(text)
        };
        Self { code, value }
    }

    /// Returns the bank's code without stripping leading zeroes.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Returns user-facing prose, absent when the field carries a credential.
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            ReturnText::Message(text) => Some(text),
            ReturnText::PushToken(_) => None,
        }
    }

    /// Returns the one-time push password for explicit use in authentication.
    pub fn push_token(&self) -> Option<&Secret<String>> {
        match &self.value {
            ReturnText::PushToken(token) => Some(token),
            ReturnText::Message(_) => None,
        }
    }

    /// Borrows the unredacted value only for wire validation and encoding.
    fn wire_text(&self) -> &str {
        match &self.value {
            ReturnText::Message(text) => text,
            ReturnText::PushToken(token) => token.reveal(),
        }
    }
}

impl fmt::Display for FeedbackMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.text().unwrap_or("[redacted]"))
    }
}

/// One return code and its associated information, in transmission order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedbackEntry {
    /// Bank feedback or a push authentication credential.
    pub message: FeedbackMessage,
    /// One-based DE position, optionally followed by comma and GD position.
    pub element: Option<String>,
    /// Positional parameters specific to the return code. Empty strings retain
    /// omitted positions before later parameters.
    pub parameters: Vec<String>,
}

/// A message-wide feedback response.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hirmg2 {
    /// Ordered feedback groups (one through 99).
    pub entries: Vec<FeedbackEntry>,
}

/// Feedback bound to one segment of the customer message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hirms2 {
    /// Segment number in the customer message.
    pub reference: u16,
    /// Ordered feedback groups (one through 99).
    pub entries: Vec<FeedbackEntry>,
}

/// Failure to interpret a segment as feedback. Never contains wire values.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum FeedbackError {
    /// The response header does not bind to the appropriate request scope.
    #[error("invalid feedback segment reference")]
    Reference,
    /// A feedback group or element violates its schema.
    #[error("invalid feedback field: {0}")]
    Field(&'static str),
}

/// Checks that a reference describes a DE or a GD within a DEG.
fn is_position(value: &str) -> bool {
    let mut parts = value.split(',');
    let positive = |s: &str| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && s.bytes().any(|b| b != b'0')
    };
    value.len() <= 7
        && parts.next().is_some_and(positive)
        && parts.next().is_none_or(positive)
        && parts.next().is_none()
}

/// Validates the canonical wire spelling and pre-escape length of an AN value.
fn text<'a>(s: &'a str, len: usize, name: &'static str) -> Result<WireText<'a>, FeedbackError> {
    if s.trim_matches(' ') != s {
        return Err(FeedbackError::Field(name));
    }
    WireText::an_required(s, len, name).map_err(|_| FeedbackError::Field(name))
}

impl FeedbackEntry {
    /// Checks syntax shared by inbound and outbound feedback groups.
    fn validate(&self, scope: Scope) -> Result<(), FeedbackError> {
        let code = self.message.code().as_bytes();
        if code.len() != 4
            || !code.iter().all(u8::is_ascii_digit)
            || !matches!(code[0], b'0' | b'3' | b'9')
        {
            return Err(FeedbackError::Field("return code"));
        }
        if self
            .element
            .as_deref()
            .is_some_and(|p| scope == Scope::Message || !is_position(p))
        {
            return Err(FeedbackError::Field("element position"));
        }
        text(self.message.wire_text(), 80, "return text")?;
        if self.parameters.len() > 10 {
            return Err(FeedbackError::Field("parameter count"));
        }
        for p in self.parameters.iter().filter(|p| !p.is_empty()) {
            text(p, 35, "return parameter")?;
        }
        Ok(())
    }
}

impl FeedbackEntry {
    /// Reads the dictionary feedback DEG used in both responses and reports.
    pub(super) fn read_group(
        segment: &ParsedSegment,
        index: usize,
        scope: Scope,
    ) -> Result<Self, FeedbackError> {
        let fields = &segment
            .deg(index)
            .ok_or(FeedbackError::Field("missing return group"))?
            .0;
        if !(3..=13).contains(&fields.len())
            || (0..fields.len()).any(|i| segment.is_binary(index, i))
        {
            return Err(FeedbackError::Field("return group layout"));
        }
        if fields[0].0.len() != 4
            || fields[1].0.len() > 7
            || fields[2].0.len() > 80
            || fields[3..].iter().any(|p| p.0.len() > 35)
        {
            return Err(FeedbackError::Field("return element length"));
        }
        let latin1 = |bytes: &[u8]| bytes.iter().copied().map(char::from).collect::<String>();
        let parameters = &fields[3..];
        let count = parameters
            .iter()
            .rposition(|p| !p.0.is_empty())
            .map_or(0, |i| i + 1);
        let entry = Self {
            message: FeedbackMessage::new(latin1(&fields[0].0), latin1(&fields[2].0)),
            element: (!fields[1].0.is_empty()).then(|| latin1(&fields[1].0)),
            parameters: parameters[..count].iter().map(|p| latin1(&p.0)).collect(),
        };
        entry.validate(scope)?;
        Ok(entry)
    }

    /// Writes one validated feedback DEG in the indicated historical scope.
    pub(super) fn write_group(
        &self,
        segment: &mut SegmentWriter<'_>,
        scope: Scope,
    ) -> Result<(), WriteError> {
        self.validate(scope).map_err(|err| match err {
            FeedbackError::Field(field) => WriteError::InvalidField(field),
            _ => WriteError::InvalidHeader,
        })?;
        let mut group = segment.deg();
        group
            .de(self.message.code().as_bytes())
            .de(self.element.as_deref().unwrap_or_default().as_bytes())
            .de(WireText::an(self.message.wire_text())?);
        for p in &self.parameters {
            group.de(WireText::an(p)?);
        }
        Ok(())
    }
}

/// Writes the ordered feedback groups for a single response.
fn write_entries(
    entries: &[FeedbackEntry],
    scope: Scope,
    seg: &mut SegmentWriter,
) -> Result<(), WriteError> {
    if !(1..=99).contains(&entries.len()) {
        return Err(WriteError::InvalidField("return group count"));
    }
    entries
        .iter()
        .try_for_each(|entry| entry.write_group(seg, scope))
}

/// Reads all groups in transmission order and checks their scope.
fn read_entries(
    segment: &ParsedSegment,
    scope: Scope,
) -> Result<Vec<FeedbackEntry>, FeedbackError> {
    if segment.deg(0).is_none() || segment.deg(99).is_some() {
        return Err(FeedbackError::Field("return group count"));
    }
    let mut entries = Vec::new();
    while segment.deg(entries.len()).is_some() {
        entries.push(FeedbackEntry::read_group(segment, entries.len(), scope)?);
    }
    Ok(entries)
}

impl SegmentPayload for Hirmg2 {
    type DecodeError = FeedbackError;

    const TYPE: &'static str = "HIRMG";
    const VERSION: u16 = 2;

    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_none()
    }

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        write_entries(&self.entries, Scope::Message, seg)
    }

    fn decode_body(segment: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        if segment.reference().is_some() {
            return Err(FeedbackError::Reference);
        }
        Ok(Self {
            entries: read_entries(segment, Scope::Message)?,
        })
    }
}

impl SegmentPayload for Hirms2 {
    type DecodeError = FeedbackError;

    const TYPE: &'static str = "HIRMS";
    const VERSION: u16 = 2;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }

    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        write_entries(&self.entries, Scope::Segment(self.reference), seg)
    }

    fn decode_body(segment: &ParsedSegment) -> Result<Self, Self::DecodeError> {
        let reference = segment.reference().ok_or(FeedbackError::Reference)?;
        Ok(Self {
            reference,
            entries: read_entries(segment, Scope::Segment(reference))?,
        })
    }
}

impl Hirmg2 {
    /// Writes a complete message-wide response.
    pub fn encode(&self, writer: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        writer.append_segment(Self::TYPE, number, Self::VERSION, |s| self.write(s))
    }
}

impl Hirms2 {
    /// Writes a complete response bound to the indicated customer segment.
    pub fn encode(&self, writer: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        writer.append_with_reference(
            Self::TYPE,
            number,
            Self::VERSION,
            Some(self.reference),
            |s| self.write(s),
        )
    }
}
