//! Request and response traits for FinTS communication.

use std::marker::PhantomData;

use super::DialogError;
use crate::{
    field::administration::feedback::{FeedbackEntry, FeedbackMessage},
    wire::ParsedSegment,
};

/// Severity level of a response code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    /// Success (0xxx).
    Success,
    /// Note/info (1xxx).
    Note,
    /// Warning (3xxx).
    Warning,
    /// Error (9xxx).
    Error,
}

impl Severity {
    /// Parses severity from the first character of a response code.
    pub fn from_code(code: &str) -> Option<Self> {
        match code.chars().next()? {
            '0' => Some(Self::Success),
            '1' => Some(Self::Note),
            '3' => Some(Self::Warning),
            '9' => Some(Self::Error),
            _ => None,
        }
    }
}

/// A response code from HIRMG or HIRMS.
#[derive(Clone)]
pub struct ResponseCode {
    /// Bank code and its display-safe text or protected credential.
    pub message: FeedbackMessage,
    /// Positional feedback parameters, including continuation tokens.
    pub parameters: Vec<String>,
    /// Severity level derived from the code.
    pub severity: Severity,
}

impl std::fmt::Debug for ResponseCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResponseCode")
            .field("message", &self.message)
            .field("severity", &self.severity)
            .finish_non_exhaustive()
    }
}

impl ResponseCode {
    /// Creates a response code, deriving severity from the code string.
    pub fn new(code: String, text: String) -> Self {
        FeedbackMessage::new(code, text).into()
    }

    /// Includes both error-class feedback and an explicit failed-order warning.
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error || self.message.code() == "3001"
    }
}

impl From<FeedbackMessage> for ResponseCode {
    fn from(message: FeedbackMessage) -> Self {
        let severity = Severity::from_code(message.code()).unwrap_or(Severity::Error);
        Self {
            message,
            severity,
            parameters: Vec::new(),
        }
    }
}

impl From<FeedbackEntry> for ResponseCode {
    fn from(entry: FeedbackEntry) -> Self {
        let mut code = Self::from(entry.message);
        code.parameters = entry.parameters;
        code
    }
}

/// Handle to a pending request, used to extract the typed response.
#[derive(Debug)]
pub struct Handle<R> {
    /// Segment numbers for this request.
    segment_nums: Vec<u16>,
    /// Marker for the request type.
    _phantom: PhantomData<R>,
}

impl<R> Handle<R> {
    /// Creates a new handle tracking the given segment numbers.
    pub(crate) fn new(segment_nums: Vec<u16>) -> Self {
        Self {
            segment_nums,
            _phantom: PhantomData,
        }
    }

    /// Returns the segment numbers tracked by this handle.
    pub fn segment_nums(&self) -> &[u16] {
        &self.segment_nums
    }
}

/// A FinTS request that can be sent to a bank.
pub trait Request: Sized {
    /// The response type for this request.
    type Response: Response;
}

/// A FinTS response that can be parsed from segments.
pub trait Response: Sized {
    /// Parses the response from collected segments.
    fn parse(segments: &ResponseSegments) -> Result<Self, DialogError>;
}

/// Segments collected for a specific request, keyed by reference.
#[derive(Debug)]
pub struct ResponseSegments {
    /// Response codes from HIRMS for this request.
    pub codes: Vec<ResponseCode>,
    /// Data segments (non-HIRMS) for this request.
    pub data: Vec<ParsedSegment>,
}

impl ResponseSegments {
    /// Creates an empty response segments collection.
    pub(crate) fn new() -> Self {
        Self {
            codes: Vec::new(),
            data: Vec::new(),
        }
    }

    /// Finds a data segment by type.
    pub fn find_segment(&self, seg_type: &str) -> Option<&ParsedSegment> {
        self.data.iter().find(|s| s.seg_type() == seg_type)
    }

    /// Returns true if any response code is an error.
    pub fn has_error(&self) -> bool {
        self.codes.iter().any(|c| c.is_error())
    }

    /// Returns the first error code, if any.
    pub fn first_error(&self) -> Option<&ResponseCode> {
        self.codes.iter().find(|c| c.is_error())
    }
}
