//! Message and segment feedback (Formals B.7.2, B.7.3 and dictionary R).

mod body;

use std::fmt;

use sec::Secret;

use crate::{
    segments::SegmentPayload,
    wire::writer::{MessageWriter, WireText, WriteError},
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

impl SegmentPayload for Hirmg2 {
    const TYPE: &'static str = "HIRMG";
    const VERSION: u16 = 2;

    fn accepts_reference(reference: Option<u16>) -> bool {
        reference.is_none()
    }
}

impl SegmentPayload for Hirms2 {
    const TYPE: &'static str = "HIRMS";
    const VERSION: u16 = 2;

    fn matches_header(&self, _number: u16, reference: Option<u16>) -> bool {
        reference == Some(self.reference)
    }
}

impl Hirmg2 {
    /// Writes a complete message-wide response.
    pub fn encode(&self, writer: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        writer.write_payload(number, None, self)
    }
}

impl Hirms2 {
    /// Writes a complete response bound to the indicated customer segment.
    pub fn encode(&self, writer: &mut MessageWriter<'_>, number: u16) -> Result<(), WriteError> {
        writer.write_payload(number, Some(self.reference), self)
    }
}
