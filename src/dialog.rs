//! Dialog management for FinTS communication.
//!
//! A [`Dialog`] manages the lifecycle of a FinTS session: initialization, business requests, and
//! termination. Create one using [`Dialog::builder()`], which returns a [`DialogBuilder`]. Call
//! [`DialogBuilder::initialize()`] to get the first message and the dialog instance.
//!
//! # Example
//!
//! ```
//! use finster::dialog::Dialog;
//! use sec::Secret;
//!
//! let (init_msg, mut dialog) = Dialog::builder(
//!     "12345678",
//!     "myuser",
//!     Secret::new("mypin".to_owned()),
//! ).initialize();
//!
//! // init_msg is ready to POST to the bank endpoint (after base64 encoding)
//! assert!(init_msg.reveal().as_bytes().starts_with(b"HNHBK:1:3+"));
//! ```

use std::fmt;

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

    /// Appends a segment payload, assigning the next segment number.
    pub fn push<T: SegmentPayload>(&mut self, payload: T) {
        let seg = Segment::new(self.next_seg_num, payload);
        seg.write_to(&mut MessageWriter::new(&mut self.payload));
        self.next_seg_num += 1;
    }
}

/// Builder for creating a [`Dialog`].
pub struct DialogBuilder {
    bank_code: String,
    user_id: String,
    pin: Secret<String>,
    product_id: Option<String>,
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

    /// Builds the dialog and returns the initialization message.
    pub fn initialize(self) -> (Secret<Message>, Dialog) {
        self.initialize_with(&mut rand::rng(), &jiff::Zoned::now())
    }

    /// Builds the dialog and returns the initialization message using provided RNG and timestamp.
    pub fn initialize_with<R: Rng>(
        self,
        rng: &mut R,
        now: &jiff::Zoned,
    ) -> (Secret<Message>, Dialog) {
        let product_id = self.product_id.unwrap_or_else(|| PRODUCT_ID.to_owned());
        let need_sync = self.system_id.is_none();

        let dialog = Dialog {
            bank_code: self.bank_code,
            user_id: self.user_id,
            pin: self.pin,
            product_id,
            system_id: self.system_id,
            dialog_id: "0".to_owned(),
            sequencer: Sequencer::new(),
        };

        let mut msg = MessageBuilder::new();
        msg.push(Hkidn::new(
            &dialog.bank_code,
            &dialog.user_id,
            dialog.system_id_str(),
        ));
        msg.push(Hkvvb::new(&dialog.product_id, "1.0.0"));
        if need_sync {
            msg.push(Hksyn::new_system_id());
        }
        let init_msg = dialog.wrap(msg, rng, now);

        (init_msg, dialog)
    }
}

/// Events returned by [`Dialog::handle()`].
#[derive(Clone, Debug)]
pub enum Output {
    /// Dialog initialized successfully.
    Initialized {
        /// System ID to persist for future sessions.
        system_id: String,
        /// Bank name from BPD.
        bank_name: Option<String>,
    },
    /// Dialog ended.
    Ended,
    /// Response message from HIRMG/HIRMS.
    Message {
        /// Response code (e.g., "0020", "3920").
        code: String,
        /// Human-readable message text.
        text: String,
        /// Segment number this message refers to, if from HIRMS.
        reference: Option<u16>,
    },
    /// Segment not recognized.
    UnknownSegment(ParsedSegment),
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

    /// Handles a response from the bank.
    ///
    /// Parses the response, checks for errors, updates internal bookkeeping (dialog ID, system ID,
    /// message number), and returns outputs for each logical response in the message.
    pub fn handle(&mut self, data: &[u8]) -> Result<Vec<Output>, DialogError> {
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

        let mut outputs = Vec::new();
        let mut bank_name = None;
        let mut has_hibpa = false;

        // Process each segment
        for seg in segments {
            match seg.seg_type() {
                "HIRMG" | "HIRMS" => {
                    self.process_response_segment(&seg, &mut outputs)?;
                }
                "HISYN" => {
                    if self.system_id.is_none()
                        && let Some(sys_id) = seg.de(0, 0)
                    {
                        self.system_id = Some(String::from_utf8_lossy(sys_id).into_owned());
                    }
                }
                "HIBPA" => {
                    has_hibpa = true;
                    bank_name = seg
                        .de(2, 0)
                        .map(|b| String::from_utf8_lossy(b).into_owned());
                }
                _ => {
                    outputs.push(Output::UnknownSegment(seg));
                }
            }
        }

        // Add Initialized after all segments processed (so system_id is available)
        if has_hibpa {
            outputs.push(Output::Initialized {
                system_id: self.system_id.clone().unwrap_or_else(|| "0".to_owned()),
                bank_name,
            });
        }

        self.sequencer.advance();
        Ok(outputs)
    }

    /// Extracts response messages from HIRMG/HIRMS, erroring on 9xxx codes.
    fn process_response_segment(
        &self,
        seg: &ParsedSegment,
        outputs: &mut Vec<Output>,
    ) -> Result<(), DialogError> {
        let reference = seg.reference();
        let mut deg_idx = 0;
        while let Some(code_bytes) = seg.de(deg_idx, 0) {
            let code = String::from_utf8_lossy(code_bytes).into_owned();
            let text = seg
                .de(deg_idx, 2)
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_default();

            if code.starts_with('9') {
                return Err(DialogError::BankError {
                    code,
                    message: text,
                });
            }

            outputs.push(Output::Message {
                code,
                text,
                reference,
            });
            deg_idx += 1;
        }
        Ok(())
    }
}
