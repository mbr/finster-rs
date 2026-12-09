//! Dialog management for FinTS communication.
//!
//! A [`Dialog`] manages the lifecycle of a FinTS session: initialization, business requests, and
//! termination. Create one using [`Dialog::new()`] with a [`DialogConfig`].
//!
//! # Example
//!
//! ```
//! use finster::dialog::{Dialog, DialogConfig, init::InitRequest};
//! use sec::Secret;
//!
//! let config = DialogConfig {
//!     bank_code: "12345678".to_owned(),
//!     user_id: "myuser".to_owned(),
//!     pin: Secret::new("mypin".to_owned()),
//!     system_id: None,
//! };
//! let mut dialog = Dialog::new(config);
//!
//! let (handle, init_msg) = dialog.init_request(&InitRequest::new())?;
//! // init_msg is ready to POST to the bank endpoint (after base64 encoding)
//! assert!(init_msg.reveal().as_bytes().starts_with(b"HNHBK:1:3+"));
//! # Ok::<(), finster::wire::writer::WriteError>(())
//! ```

pub mod init;
pub mod request;
#[cfg(test)]
mod tests;

use std::{collections::HashMap, fmt};

use init::InitRequest;
use rand::Rng;
use request::{Handle, Request, Response, ResponseCode, ResponseSegments};
use sec::Secret;
use thiserror::Error;

use crate::{
    administration::{
        envelope::{EnvelopeError, Hisyn4, Hnhbk3, Hnhbs1, SyncData},
        feedback::{FeedbackError, FeedbackMessage, Hirmg2, Hirms2},
        misc::{Hkidn2, Hksyn3, Hkvvb3},
    },
    parse_message,
    security::{
        SecurityError,
        envelope::{Hnsha2, Hnshk4, Hnvsd1, Hnvsk3},
    },
    segments::{DecodeError, Segment, SegmentPayload},
    wire::{
        ParseError, ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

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
        for &seg_num in handle.segment_nums() {
            if let Some(segs) = self.by_reference.get(&seg_num) {
                combined.codes.extend(segs.codes.iter().cloned());
                combined.data.extend(segs.data.iter().cloned());
            }
        }

        // Check for errors first
        if let Some(err) = self
            .global_codes
            .iter()
            .find(|code| code.is_error())
            .or_else(|| combined.first_error())
        {
            return Err(DialogError::BankError {
                message: err.message.clone(),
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
        fmt::Display::fmt(self, f)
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
pub struct MessageBuilder {
    /// Serialized business segments.
    payload: Vec<u8>,
    /// Next segment number to assign.
    next_seg_num: u16,
}

impl Default for MessageBuilder {
    fn default() -> Self {
        Self {
            payload: Vec::new(),
            next_seg_num: 3,
        }
    }
}

impl MessageBuilder {
    /// Creates a new empty message builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a segment payload, assigning the next segment number. Returns the assigned number.
    pub fn push<T: SegmentPayload>(&mut self, payload: T) -> Result<u16, WriteError> {
        let seg_num = self.next_seg_num;
        // Leave positions for both trailers before the B.8 envelope (998/999).
        if seg_num > 995 {
            return Err(WriteError::InvalidHeader);
        }
        let seg = Segment::new(seg_num, payload);
        seg.write_to(&mut MessageWriter::new(&mut self.payload))?;
        self.next_seg_num += 1;
        Ok(seg_num)
    }
}

/// Configuration for creating a [`Dialog`].
pub struct DialogConfig {
    /// Bank code (BLZ).
    pub bank_code: String,
    /// User identifier.
    pub user_id: String,
    /// Authentication PIN.
    pub pin: Secret<String>,
    /// Previously obtained system ID, if any.
    pub system_id: Option<String>,
}

/// Errors that can occur during dialog processing.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum DialogError {
    /// Response parsing failed.
    #[error("parse error: {0}")]
    Parse(#[source] ParseError),

    /// A message boundary or synchronization segment violates its schema.
    #[error("invalid bank response: {0}")]
    InvalidEnvelope(#[source] DecodeError<EnvelopeError>),

    /// The declared message size or trailer number disagrees with the frame.
    #[error("inconsistent message length or trailer number")]
    InconsistentFrame,

    /// The binary security container violates its declared schema.
    #[error("invalid bank response container: {0}")]
    InvalidContainer(#[source] DecodeError<SecurityError>),

    /// Bank parameters violate their declared schema.
    #[error("invalid bank parameters: {0}")]
    InvalidParameter(#[source] DecodeError<crate::administration::parameters::ParameterError>),

    /// A bank feedback segment violates its declared schema.
    #[error("invalid bank feedback: {0}")]
    InvalidFeedback(#[source] DecodeError<FeedbackError>),

    /// Response missing expected segment.
    #[error("missing segment: {0}")]
    MissingSegment(&'static str),

    /// Bank returned an error response.
    #[error("bank error {message}")]
    BankError {
        /// Original classified feedback; normal bank rejection text is printable.
        message: FeedbackMessage,
    },
}

impl From<ParseError> for DialogError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}

/// FinTS dialog.
///
/// Manages message sequencing and dialog IDs. Create via [`Dialog::new()`].
pub struct Dialog {
    /// Bank code (BLZ).
    bank_code: String,
    /// User identifier.
    user_id: String,
    /// Authentication PIN.
    pin: Secret<String>,
    /// System ID assigned by the bank, or `None` if not yet synchronized.
    system_id: Option<String>,
    /// Dialog ID assigned by the bank, or `"0"` for the initial message.
    dialog_id: String,
    /// Request segment awaiting a mode-0 synchronization response.
    sync_reference: Option<u16>,
    /// Message and security reference sequencing.
    sequencer: Sequencer,
}

impl Dialog {
    /// Creates a new dialog from configuration.
    pub fn new(config: DialogConfig) -> Self {
        Self {
            bank_code: config.bank_code,
            user_id: config.user_id,
            pin: config.pin,
            system_id: config.system_id,
            dialog_id: "0".to_owned(),
            sync_reference: None,
            sequencer: Sequencer::new(),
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
    pub fn init_request(
        &mut self,
        req: &InitRequest,
    ) -> Result<(Handle<InitRequest>, Secret<Message>), WriteError> {
        self.init_request_with(req, &mut rand::rng(), &jiff::Zoned::now())
    }

    /// Creates the initialization request message with provided RNG and timestamp.
    pub fn init_request_with<R: Rng>(
        &mut self,
        req: &InitRequest,
        rng: &mut R,
        now: &jiff::Zoned,
    ) -> Result<(Handle<InitRequest>, Secret<Message>), WriteError> {
        let need_sync = self.system_id.is_none();

        let mut msg = MessageBuilder::new();
        let seg_idn = msg.push(Hkidn2::new(
            &self.bank_code,
            &self.user_id,
            self.system_id_str(),
        ))?;
        let seg_vvb = msg.push(Hkvvb3::new(req.product_id(), req.product_version()))?;
        let seg_syn = if need_sync {
            Some(msg.push(Hksyn3::new_system_id())?)
        } else {
            None
        };

        let message = self.wrap(msg, rng, now)?;
        self.sync_reference = seg_syn;

        let mut segment_nums = vec![seg_idn, seg_vvb];
        if let Some(n) = seg_syn {
            segment_nums.push(n);
        }

        Ok((Handle::new(segment_nums), message))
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
    ) -> Result<Secret<Message>, WriteError> {
        let datetime = now.datetime();
        let msg_num = u16::try_from(self.sequencer.message_number())
            .map_err(|_| WriteError::InvalidField("Nachrichtennummer"))?;
        let security_reference = format!("{}", rng.random_range(1..100_000_000_000_000u64));
        let system_id = self.system_id_str();

        // Inner: HNSHK(2) + business segments + HNSHA
        let mut inner = Vec::new();
        let hnshk = Hnshk4::one_step(
            2,
            &security_reference,
            self.sequencer.security_ref_number,
            &self.bank_code,
            &self.user_id,
            system_id,
            datetime,
        );
        hnshk.write_to(&mut MessageWriter::new(&mut inner))?;
        inner.extend(msg.payload);

        let hnsha_seg_num = msg.next_seg_num;
        let hnsha = Hnsha2::pin_only(hnsha_seg_num, &security_reference, self.pin.reveal());
        hnsha.write_to(&mut MessageWriter::new(&mut inner))?;
        let hnhbs_seg_num = hnsha_seg_num + 1;

        // Outer: HNVSK(998) + HNVSD(999, inner) + HNHBS
        let mut body = Vec::new();
        let hnvsk = Hnvsk3::pin_tan(&self.bank_code, &self.user_id, system_id, datetime);
        hnvsk.write_to(&mut MessageWriter::new(&mut body))?;

        let hnvsd = Hnvsd1::new(999, inner);
        hnvsd.write_to(&mut MessageWriter::new(&mut body))?;

        let hnhbs = Segment::new(hnhbs_seg_num, Hnhbs1::new(msg_num));
        hnhbs.write_to(&mut MessageWriter::new(&mut body))?;

        // Header: HNHBK(1) with computed message size
        let hnhbk = Hnhbk3::new(&self.dialog_id, msg_num, body.len())?;
        let mut bytes = Vec::new();
        hnhbk.write_to(&mut MessageWriter::new(&mut bytes))?;
        bytes.extend(body);

        Ok(Secret::new(Message(bytes)))
    }

    /// Handles a response from the bank, returning parsed responses.
    ///
    /// Commits the IDs and advances the counters only after an accepted reply.
    /// Bank rejections remain available for inspection in [`Responses`].
    pub fn handle(&mut self, data: &[u8]) -> Result<Responses, DialogError> {
        let outer_segments = parse_message(data)?;

        let header = outer_segments
            .first()
            .filter(|s| s.seg_type() == Hnhbk3::TYPE)
            .ok_or(DialogError::MissingSegment(Hnhbk3::TYPE))?;
        let header = header
            .decode_as::<Hnhbk3>()
            .map_err(DialogError::InvalidEnvelope)?;
        let trailer = outer_segments
            .last()
            .expect("header present")
            .decode_as::<Hnhbs1>()
            .map_err(DialogError::InvalidEnvelope)?;
        if header.message_size != data.len() as u64
            || header.message_number != trailer.message_number
        {
            return Err(DialogError::InconsistentFrame);
        }
        let payload = outer_segments.iter().find(|s| s.seg_type() == Hnvsd1::TYPE);
        let segments = if let Some(payload) = payload {
            let container = payload
                .decode_as::<Hnvsd1>()
                .map_err(DialogError::InvalidContainer)?;
            parse_message(container.data.reveal())?
        } else if let [_, status, trailer] = outer_segments.as_slice()
            && status.seg_type() == Hirmg2::TYPE
            && trailer.seg_type() == Hnhbs1::TYPE
        {
            // Formals B.7.6 permits an unwrapped global status on dialog abort.
            vec![status.clone()]
        } else {
            return Err(DialogError::MissingSegment("HNVSD"));
        };

        let mut global_codes = Vec::new();
        let mut by_reference: HashMap<u16, ResponseSegments> = HashMap::new();
        let mut unref_segments = Vec::new();

        // Process each segment
        for seg in segments {
            match seg.seg_type() {
                Hirmg2::TYPE => {
                    let feedback = seg
                        .decode_as::<Hirmg2>()
                        .map_err(DialogError::InvalidFeedback)?;
                    global_codes.extend(
                        feedback
                            .entries
                            .into_iter()
                            .map(|entry| ResponseCode::from(entry.message)),
                    );
                }
                Hirms2::TYPE => {
                    let feedback = seg
                        .decode_as::<Hirms2>()
                        .map_err(DialogError::InvalidFeedback)?;
                    let response = by_reference
                        .entry(feedback.reference)
                        .or_insert_with(ResponseSegments::new);
                    response.codes.extend(
                        feedback
                            .entries
                            .into_iter()
                            .map(|entry| ResponseCode::from(entry.message)),
                    );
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

        if global_codes.is_empty() {
            return Err(DialogError::MissingSegment("HIRMG status"));
        }
        let global_error = global_codes.iter().any(ResponseCode::is_error);
        if payload.is_none() && !global_error {
            return Err(DialogError::MissingSegment("HNVSD"));
        }
        if !global_error && !by_reference.values().any(ResponseSegments::has_error) {
            if let Some(reference) = self.sync_reference {
                let system_id = by_reference
                    .get(&reference)
                    .and_then(|segments| segments.find_segment(Hisyn4::TYPE))
                    .ok_or(DialogError::MissingSegment("HISYN system ID"))?;
                let sync = system_id
                    .decode_as::<Hisyn4>()
                    .map_err(DialogError::InvalidEnvelope)?;
                let SyncData::SystemId(id) = sync.data else {
                    return Err(DialogError::MissingSegment("HISYN system ID"));
                };
                self.system_id = Some(id);
                self.sync_reference = None;
            }
            self.dialog_id = header.dialog_id;
            self.sequencer.advance();
        }

        Ok(Responses {
            global_codes,
            by_reference,
            unref_segments,
        })
    }
}
