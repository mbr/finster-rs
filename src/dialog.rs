//! Dialog management for FinTS communication.
//!
//! A [`Dialog`] manages the lifecycle of a FinTS session: initialization, business requests, and
//! termination. Create one using [`Dialog::builder()`], which returns a [`DialogBuilder`].
//!
//! # Example
//!
//! ```
//! use finster::dialog::Dialog;
//! use sec::Secret;
//!
//! let mut dialog = Dialog::builder(
//!     "12345678",
//!     "myuser",
//!     Secret::new("mypin".to_owned()),
//! ).build();
//!
//! let (handle, init_msg) = dialog.init_request();
//! // init_msg is ready to POST to the bank endpoint (after base64 encoding)
//! assert!(init_msg.reveal().as_bytes().starts_with(b"HNHBK:1:3+"));
//! ```

use std::{collections::HashMap, fmt, marker::PhantomData};

use rand::Rng;
use sec::Secret;
use thiserror::Error;

use crate::{
    PRODUCT_ID, parse_message,
    segments::{
        Segment, SegmentPayload, hkidn::Hkidn, hksyn::Hksyn, hkvvb::Hkvvb, hnhbk::Hnhbk,
        hnhbs::Hnhbs, hnsha::Hnsha, hnshk::Hnshk, hnvsd::Hnvsd, hnvsk::Hnvsk,
    },
    wire::{MessageWriter, ParseError, ParsedSegment},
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
#[derive(Clone, Debug)]
pub struct ResponseCode {
    /// The 4-digit code (e.g., "0020", "3920").
    pub code: String,
    /// Human-readable message text.
    pub text: String,
    /// Severity level derived from the code.
    pub severity: Severity,
}

impl ResponseCode {
    /// Creates a response code, deriving severity from the code string.
    pub fn new(code: String, text: String) -> Self {
        let severity = Severity::from_code(&code).unwrap_or(Severity::Error);
        Self {
            code,
            text,
            severity,
        }
    }

    /// Returns true if this is an error code (9xxx).
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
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
    fn new(segment_nums: Vec<u16>) -> Self {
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
    fn new() -> Self {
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

/// Parsed responses from the bank.
pub struct Responses {
    /// Global response codes from HIRMG.
    pub global_codes: Vec<ResponseCode>,
    /// Segments grouped by their reference field.
    by_reference: HashMap<u16, ResponseSegments>,
    /// Segments without a reference (global data).
    unref_segments: Vec<ParsedSegment>,
}

impl Responses {
    /// Extracts the typed response for a handle.
    pub fn get<R: Request>(&self, handle: &Handle<R>) -> Result<R::Response, DialogError> {
        // Collect all segments for all segment numbers in the handle
        let mut combined = ResponseSegments::new();
        for &seg_num in &handle.segment_nums {
            if let Some(segs) = self.by_reference.get(&seg_num) {
                combined.codes.extend(segs.codes.iter().cloned());
                combined.data.extend(segs.data.iter().cloned());
            }
        }

        // Check for errors first
        if let Some(err) = combined.first_error() {
            return Err(DialogError::BankError {
                code: err.code.clone(),
                message: err.text.clone(),
            });
        }

        R::Response::parse(&combined)
    }

    /// Returns all unreferenced segments (global data like BPD).
    pub fn unreferenced(&self) -> &[ParsedSegment] {
        &self.unref_segments
    }
}

/// Tracks message sequencing for outgoing FinTS messages.
///
/// FinTS dialogs use two independent counters:
///
/// - **Message number**: Increments with each request sent to the bank. Client and bank maintain
///   separate counters (the bank's responses are numbered independently). Starts at 1 for the
///   dialog initialization message.
///
/// - **Security reference number**: Increments with each signature operation. Used as a nonce in
///   the `HNSHK` segment to prevent replay attacks. The bank tracks this value and rejects
///   messages with reused or out-of-sequence numbers.
///
/// Both counters reset when a new dialog begins.
#[derive(Clone, Debug)]
pub struct Sequencer {
    /// Next message number to use.
    message_number: u32,
    /// Next security reference number to use.
    security_ref_number: u32,
}

impl Default for Sequencer {
    fn default() -> Self {
        Self::new()
    }
}

impl Sequencer {
    /// Creates a new sequencer with counters starting at 1.
    pub fn new() -> Self {
        Self {
            message_number: 1,
            security_ref_number: 1,
        }
    }

    /// Returns the current message number without incrementing.
    pub fn message_number(&self) -> u32 {
        self.message_number
    }

    /// Advances to the next message, incrementing both counters.
    ///
    /// Call this after successfully sending a message and receiving a response.
    pub fn advance(&mut self) {
        // For one-step PIN/TAN, these always increment together (one signature per message).
        // They could diverge with multi-signature messages or two-step TAN flows.
        self.message_number += 1;
        self.security_ref_number += 1;
    }
}

/// A rendered FinTS message ready for transmission.
///
/// Contains the raw wire-format bytes. Typically wrapped in [`Secret<Message>`] since messages
/// contain the PIN in their HNSHA segment.
pub struct Message(Vec<u8>);

impl Message {
    /// Returns the raw message bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Consumes the message and returns the raw bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", String::from_utf8_lossy(&self.0))
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Message({} bytes)", self.0.len())
    }
}

/// Accumulates business segments for a FinTS message.
///
/// Segments are numbered automatically starting at 3 (after HNSHK which is segment 2). Pass to
/// [`Dialog::wrap()`] to produce the complete message with security envelope.
#[derive(Default)]
pub struct MessageBuilder {
    /// Serialized business segments.
    payload: Vec<u8>,
    /// Next segment number to assign.
    next_seg_num: u16,
}

impl MessageBuilder {
    /// Creates a new empty message builder.
    pub fn new() -> Self {
        Self {
            payload: Vec::new(),
            next_seg_num: 3,
        }
    }

    /// Appends a segment payload, assigning the next segment number. Returns the assigned number.
    pub fn push<T: SegmentPayload>(&mut self, payload: T) -> u16 {
        let seg_num = self.next_seg_num;
        let seg = Segment::new(seg_num, payload);
        seg.write_to(&mut MessageWriter::new(&mut self.payload));
        self.next_seg_num += 1;
        seg_num
    }
}

/// Builder for creating a [`Dialog`].
pub struct DialogBuilder {
    /// Bank code (BLZ).
    bank_code: String,
    /// User identifier.
    user_id: String,
    /// Authentication PIN.
    pin: Secret<String>,
    /// Product identifier.
    product_id: Option<String>,
    /// Previously obtained system ID.
    system_id: Option<String>,
}

impl DialogBuilder {
    /// Sets a custom product ID (defaults to [`PRODUCT_ID`]).
    pub fn product_id<I: Into<String>>(mut self, id: I) -> Self {
        self.product_id = Some(id.into());
        self
    }

    /// Sets a previously obtained system ID to skip synchronization.
    pub fn system_id<I: Into<String>>(mut self, id: I) -> Self {
        self.system_id = Some(id.into());
        self
    }

    /// Builds the dialog.
    pub fn build(self) -> Dialog {
        Dialog {
            bank_code: self.bank_code,
            user_id: self.user_id,
            pin: self.pin,
            product_id: self.product_id.unwrap_or_else(|| PRODUCT_ID.to_owned()),
            system_id: self.system_id,
            dialog_id: "0".to_owned(),
            sequencer: Sequencer::new(),
        }
    }
}

/// Errors that can occur during dialog processing.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum DialogError {
    /// Response parsing failed.
    #[error("parse error: {0}")]
    Parse(#[source] ParseError),

    /// Response missing expected segment.
    #[error("missing segment: {0}")]
    MissingSegment(&'static str),

    /// Bank returned an error response.
    #[error("bank error {code}: {message}")]
    BankError {
        /// Response code.
        code: String,
        /// Error message.
        message: String,
    },
}

impl From<ParseError> for DialogError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}

/// Dialog initialization request marker.
pub struct InitRequest {
    _private: (),
}

/// Response to dialog initialization.
#[derive(Clone, Debug)]
pub struct InitResponse {
    /// System ID to persist for future sessions.
    pub system_id: String,
    /// Bank name from BPD.
    pub bank_name: Option<String>,
    /// Response codes from the bank.
    pub codes: Vec<ResponseCode>,
}

impl Request for InitRequest {
    type Response = InitResponse;
}

impl Response for InitResponse {
    fn parse(segments: &ResponseSegments) -> Result<Self, DialogError> {
        // System ID from HISYN
        let system_id = segments
            .find_segment("HISYN")
            .and_then(|s| s.de(0, 0))
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_else(|| "0".to_owned());

        // Bank name from HIBPA
        let bank_name = segments
            .find_segment("HIBPA")
            .and_then(|s| s.de(2, 0))
            .map(|b| String::from_utf8_lossy(b).into_owned());

        Ok(Self {
            system_id,
            bank_name,
            codes: segments.codes.clone(),
        })
    }
}

/// FinTS dialog.
///
/// Manages message sequencing and dialog IDs. Create via [`Dialog::builder()`].
pub struct Dialog {
    /// Bank code (BLZ).
    bank_code: String,
    /// User identifier.
    user_id: String,
    /// Authentication PIN.
    pin: Secret<String>,
    /// Product identifier for HKVVB.
    product_id: String,
    /// System ID assigned by the bank, or `None` if not yet synchronized.
    system_id: Option<String>,
    /// Dialog ID assigned by the bank, or `"0"` for the initial message.
    dialog_id: String,
    /// Message and security reference sequencing.
    sequencer: Sequencer,
}

impl Dialog {
    /// Creates a new dialog builder with required credentials.
    pub fn builder(
        bank_code: impl Into<String>,
        user_id: impl Into<String>,
        pin: Secret<String>,
    ) -> DialogBuilder {
        DialogBuilder {
            bank_code: bank_code.into(),
            user_id: user_id.into(),
            pin,
            product_id: None,
            system_id: None,
        }
    }

    /// Returns the current system ID, if known.
    pub fn system_id(&self) -> Option<&str> {
        self.system_id.as_deref()
    }

    /// Returns the system ID as a string, defaulting to "0" if not yet assigned.
    fn system_id_str(&self) -> &str {
        self.system_id.as_deref().unwrap_or("0")
    }

    /// Creates the initialization request message.
    pub fn init_request(&self) -> (Handle<InitRequest>, Secret<Message>) {
        self.init_request_with(&mut rand::rng(), &jiff::Zoned::now())
    }

    /// Creates the initialization request message with provided RNG and timestamp.
    pub fn init_request_with<R: Rng>(
        &self,
        rng: &mut R,
        now: &jiff::Zoned,
    ) -> (Handle<InitRequest>, Secret<Message>) {
        let need_sync = self.system_id.is_none();

        let mut msg = MessageBuilder::new();
        let seg_idn = msg.push(Hkidn::new(
            &self.bank_code,
            &self.user_id,
            self.system_id_str(),
        ));
        let seg_vvb = msg.push(Hkvvb::new(&self.product_id, "1.0.0"));
        let seg_syn = if need_sync {
            Some(msg.push(Hksyn::new_system_id()))
        } else {
            None
        };

        let message = self.wrap(msg, rng, now);

        let mut segment_nums = vec![seg_idn, seg_vvb];
        if let Some(n) = seg_syn {
            segment_nums.push(n);
        }

        (Handle::new(segment_nums), message)
    }

    /// Wraps business segments in a complete FinTS message with security envelope.
    ///
    /// Constructs the full message: HNHBK header, HNVSK/HNVSD encryption wrapper containing
    /// HNSHK signature header, the business segments from `msg`, and HNSHA signature footer,
    /// followed by HNHBS trailer.
    pub fn wrap<R: Rng>(
        &self,
        msg: MessageBuilder,
        rng: &mut R,
        now: &jiff::Zoned,
    ) -> Secret<Message> {
        let datetime = now.datetime();
        let msg_num = self.sequencer.message_number() as u16;
        let security_reference = format!("{}", rng.random_range(0..100_000_000_000_000u64));
        let system_id = self.system_id_str();

        // Inner: HNSHK(2) + business segments + HNSHA
        let mut inner = Vec::new();
        let hnshk = Hnshk::one_step(
            2,
            &security_reference,
            self.sequencer.security_ref_number,
            &self.bank_code,
            &self.user_id,
            system_id,
            datetime,
        );
        hnshk.write_to(&mut MessageWriter::new(&mut inner));
        inner.extend(msg.payload);

        let hnsha_seg_num = msg.next_seg_num;
        let hnsha = Hnsha::pin_only(hnsha_seg_num, &security_reference, self.pin.reveal());
        hnsha.write_to(&mut MessageWriter::new(&mut inner));
        let hnhbs_seg_num = hnsha_seg_num + 1;

        // Outer: HNVSK(998) + HNVSD(999, inner) + HNHBS
        let mut body = Vec::new();
        let hnvsk = Hnvsk::pin_tan(&self.bank_code, &self.user_id, system_id, datetime);
        hnvsk.write_to(&mut MessageWriter::new(&mut body));

        let hnvsd = Hnvsd::new(999, inner);
        hnvsd.write_to(&mut MessageWriter::new(&mut body));

        let hnhbs = Segment::new(hnhbs_seg_num, Hnhbs::new(msg_num));
        hnhbs.write_to(&mut MessageWriter::new(&mut body));

        // Header: HNHBK(1) with computed message size
        let hnhbk = Hnhbk::new(&self.dialog_id, msg_num, body.len());
        let mut bytes = Vec::new();
        hnhbk.write_to(&mut MessageWriter::new(&mut bytes));
        bytes.extend(body);

        Secret::new(Message(bytes))
    }

    /// Handles a response from the bank, returning parsed responses.
    ///
    /// Updates internal bookkeeping (dialog ID, system ID, message number).
    pub fn handle(&mut self, data: &[u8]) -> Result<Responses, DialogError> {
        let outer_segments = parse_message(data)?;

        // Extract dialog_id from HNHBK (outer)
        if let Some(hnhbk) = outer_segments.iter().find(|s| s.seg_type() == "HNHBK")
            && let Some(dialog_id) = hnhbk.de(1, 0)
        {
            self.dialog_id = String::from_utf8_lossy(dialog_id).into_owned();
        }

        // Extract inner segments from HNVSD
        let hnvsd = outer_segments
            .iter()
            .find(|s| s.seg_type() == "HNVSD")
            .ok_or(DialogError::MissingSegment("HNVSD"))?;
        let inner_data = hnvsd
            .de(0, 0)
            .ok_or(DialogError::MissingSegment("HNVSD data"))?;
        let segments = parse_message(inner_data)?;

        let mut global_codes = Vec::new();
        let mut by_reference: HashMap<u16, ResponseSegments> = HashMap::new();
        let mut unref_segments = Vec::new();

        // Process each segment
        for seg in segments {
            match seg.seg_type() {
                "HIRMG" => {
                    // Global response codes
                    Self::extract_codes(&seg, &mut global_codes);
                }
                "HIRMS" => {
                    // Per-segment response codes
                    if let Some(reference) = seg.reference() {
                        let entry = by_reference
                            .entry(reference)
                            .or_insert_with(ResponseSegments::new);
                        Self::extract_codes(&seg, &mut entry.codes);
                    }
                }
                "HISYN" => {
                    // Update system ID
                    if self.system_id.is_none()
                        && let Some(sys_id) = seg.de(0, 0)
                    {
                        self.system_id = Some(String::from_utf8_lossy(sys_id).into_owned());
                    }
                    // Also store in responses
                    if let Some(reference) = seg.reference() {
                        by_reference
                            .entry(reference)
                            .or_insert_with(ResponseSegments::new)
                            .data
                            .push(seg);
                    } else {
                        unref_segments.push(seg);
                    }
                }
                _ => {
                    // Data segment - store by reference
                    if let Some(reference) = seg.reference() {
                        by_reference
                            .entry(reference)
                            .or_insert_with(ResponseSegments::new)
                            .data
                            .push(seg);
                    } else {
                        unref_segments.push(seg);
                    }
                }
            }
        }

        self.sequencer.advance();

        Ok(Responses {
            global_codes,
            by_reference,
            unref_segments,
        })
    }

    /// Extracts response codes from a HIRMG/HIRMS segment.
    fn extract_codes(seg: &ParsedSegment, codes: &mut Vec<ResponseCode>) {
        let mut deg_idx = 0;
        while let Some(code_bytes) = seg.de(deg_idx, 0) {
            let code = String::from_utf8_lossy(code_bytes).into_owned();
            let text = seg
                .de(deg_idx, 2)
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_default();
            codes.push(ResponseCode::new(code, text));
            deg_idx += 1;
        }
    }
}
