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
    field::{
        administration::feedback::{Feedback, FeedbackMessage, Scope},
        security::envelope::Authentication,
    },
    parse_message,
    segments::{
        DecodeError, Segment, SegmentPayload,
        hi::{Hirmg2, Hirms2},
        hk::{Hkidn2, Hksyn3, Hkvvb3},
        hn::{Hnhbk3, Hnhbs1, Hnsha2, Hnshk4, Hnvsd1, Hnvsk3},
    },
    wire::{
        ParseError, ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// The signature header precedes every order in a signed customer message.
pub(crate) const SIGNATURE_HEADER: u16 = 2;

/// Parsed responses from the bank.
pub struct Responses {
    /// Initialization orders covered by the typed request, if any.
    init: Option<init::Pending>,
    /// Inner segments retained in wire order for parameter and TAN processing.
    raw: Vec<ParsedSegment>,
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
        if self
            .init
            .is_none_or(|init| !init.references().eq(handle.segment_nums().iter().copied()))
        {
            return Err(DialogError::InconsistentFrame);
        }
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
                feedback: self.bank_feedback(),
            });
        }

        R::Response::parse(&combined)
    }

    /// Returns decrypted segments in transmission order.
    pub(crate) fn raw(&self) -> &[ParsedSegment] {
        &self.raw
    }

    /// Separates a companion job and its feedback before checking the main job.
    pub(crate) fn take_companion(&mut self, reference: u16) -> ResponseSegments {
        self.raw.retain(|s| s.reference() != Some(reference));
        self.take_segments(reference)
    }

    /// Removes the data and status associated with a single customer segment.
    fn take_segments(&mut self, reference: u16) -> ResponseSegments {
        self.by_reference
            .remove(&reference)
            .unwrap_or_else(ResponseSegments::new)
    }

    /// Collects the job response, including a validated final `HKTAN` if present.
    pub(crate) fn into_job_segments(
        mut self,
        reference: u16,
        job: &str,
        final_hktan: Option<u16>,
    ) -> Result<ResponseSegments, DialogError> {
        // A standalone final HKTAN may carry the instant transfer's HIIPZ.
        // Never combine two competing sources of order data or acknowledgments.
        let reference = if job == "HKIPZ"
            && let Some(n) = final_hktan.filter(|n| *n != reference)
            && let Some(status) = self.by_reference.get(&n)
            && (status.data.iter().any(|s| s.seg_type() == "HIIPZ")
                || status
                    .codes
                    .iter()
                    .any(|c| matches!(c.message.code(), "3045" | "3046")))
        {
            if self.by_reference.contains_key(&reference)
                || !status
                    .codes
                    .iter()
                    .any(|c| matches!(c.message.code(), "0020" | "3045" | "3046"))
            {
                return Err(DialogError::InconsistentFrame);
            }
            n
        } else {
            reference
        };
        if self.raw.iter().any(|s| {
            !matches!(
                s.seg_type(),
                "HIRMG" | "HIRMS" | "HNSHK" | "HNSHA" | "HITAN"
            ) && s.reference() != Some(reference)
                && !(job == "HKSZT" && s.seg_type() == "HISZT" && s.reference().is_none())
        }) {
            return Err(DialogError::InconsistentFrame);
        }
        let mut segments = self.take_segments(reference);
        // PIN/TAN B.4.2.1 and B.4.2.2: final feedback refers to the order
        // even when indexed by the standalone HKTAN. Only 0020 explicitly
        // reports execution; receipt of a segment or a valid TAN does not.
        if let Some(n) = final_hktan
            && let Some(status) = self.by_reference.get_mut(&n)
            && status.codes.iter().any(|c| c.message.code() == "0020")
        {
            if !segments.codes.is_empty()
                || status
                    .codes
                    .iter()
                    .any(|c| !matches!(c.message.code(), "0020" | "3070"))
            {
                return Err(DialogError::InconsistentFrame);
            }
            segments.codes = std::mem::take(&mut status.codes);
        }
        // Never discard an order warning or a competing final disposition
        // when selecting one reference. Authorization consumed the exemption.
        let mut summary = false;
        let mut exempt = false;
        for (r, code) in self.feedback() {
            match code.message.code() {
                "3060" if r.is_none() => summary = true,
                "3076"
                    if final_hktan.is_none()
                        && self.raw.iter().any(|s| s.seg_type() == "HITAN") =>
                {
                    exempt = true
                }
                "3913" if final_hktan.is_some() => (),
                "0010" | "0020" if r.is_some() && r == final_hktan => {
                    return Err(DialogError::InconsistentFrame);
                }
                _ if code.severity == request::Severity::Warning => {
                    return Err(DialogError::InconsistentFrame);
                }
                _ => (),
            }
        }
        let explained = exempt
            || segments
                .codes
                .iter()
                .any(|c| c.severity == request::Severity::Warning && c.message.code() != "3060");
        if (summary && !explained)
            || segments
                .codes
                .iter()
                .filter(|c| matches!(c.message.code(), "0010" | "0020"))
                .count()
                > 1
        {
            return Err(DialogError::InconsistentFrame);
        }
        // Formals B.7 permits omission of a redundant HIRMS. Inherit only
        // receipt, never execution, for a sole unchallenged order with its
        // own confirmation. The job still validates its layout and order ID.
        if matches!(
            job,
            "HKCSE" | "HKCSA" | "HKCME" | "HKCDE" | "HKDSE" | "HKDME" | "HKDDE"
        ) && final_hktan.is_none()
            && !self
                .raw
                .iter()
                .any(|s| matches!(s.seg_type(), "HITAN" | "HIRMS"))
            && let [global] = self.global_codes.as_slice()
            && global.message.code() == "0010"
            && let [confirmation] = segments.data.as_slice()
            && confirmation.seg_type().strip_prefix("HI") == job.strip_prefix("HK")
        {
            segments.codes.push(global.clone());
        }
        if job == "HKSZT" {
            segments.data.extend(
                self.unref_segments
                    .into_iter()
                    .filter(|s| s.seg_type() == "HISZT"),
            );
        }
        Ok(segments)
    }

    /// The signature header is a customer segment (Formals B.7.3), but never
    /// an order. Only an explicit rejection can refer to it, not data or an
    /// acknowledgment. Check all other bindings even on a dialog abort.
    pub(crate) fn validate_references(&self, references: &[u16]) -> Result<(), DialogError> {
        let valid = self.by_reference.iter().all(|(reference, reply)| {
            if *reference == SIGNATURE_HEADER {
                reply.data.is_empty() && reply.codes.iter().all(ResponseCode::is_error)
            } else {
                references.contains(reference)
            }
        });
        if valid {
            Ok(())
        } else if self.feedback().any(|(_, code)| code.is_error()) {
            Err(DialogError::InvalidReferences {
                feedback: self.bank_feedback(),
            })
        } else {
            Err(DialogError::InconsistentFrame)
        }
    }

    /// Visits the remaining feedback groups in wire order, not hash map order.
    pub(crate) fn feedback(&self) -> impl Iterator<Item = (Option<u16>, &ResponseCode)> {
        self.raw
            .iter()
            .filter_map(|segment| match segment.seg_type() {
                "HIRMG" => Some((None, &self.global_codes)),
                "HIRMS" => {
                    let reference = segment.reference()?;
                    Some((Some(reference), &self.by_reference.get(&reference)?.codes))
                }
                _ => None,
            })
            .flat_map(|(reference, codes)| codes.iter().map(move |code| (reference, code)))
    }

    /// Copies the decoded entries for an error that outlives this response.
    pub(crate) fn bank_feedback(&self) -> Vec<Feedback> {
        self.feedback()
            .map(|(_, code)| Feedback::from(code))
            .collect()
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
        self.push_ref(&payload)
    }

    /// Appends a frozen order without copying or consuming its payment document.
    pub(crate) fn push_ref<T: SegmentPayload>(&mut self, payload: &T) -> Result<u16, WriteError> {
        let seg_num = self.next_seg_num;
        // Leave positions for both trailers before the B.8 envelope (998/999).
        if seg_num > 995 {
            return Err(WriteError::InvalidHeader);
        }
        MessageWriter::new(&mut self.payload).write_payload(seg_num, None, payload)?;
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
    InvalidEnvelope(#[source] DecodeError),

    /// Framing, security profile or request correlation is inconsistent.
    #[error("inconsistent FinTS frame or response reference")]
    InconsistentFrame,

    /// The reply reports a rejection but fails request correlation.
    #[error("inconsistent FinTS frame or response reference")]
    InvalidReferences {
        /// Unverified diagnostics, not evidence about the submitted order.
        feedback: Vec<Feedback>,
    },

    /// The binary security container violates its declared schema.
    #[error("invalid bank response container: {0}")]
    InvalidContainer(#[source] DecodeError),

    /// Bank parameters violate their declared schema.
    #[error("invalid bank parameters: {0}")]
    InvalidParameter(#[source] DecodeError),

    /// A bank feedback segment violates its declared schema.
    #[error("invalid bank feedback: {0}")]
    InvalidFeedback(#[source] DecodeError),

    /// Response missing expected segment.
    #[error("missing segment: {0}")]
    MissingSegment(&'static str),

    /// Bank returned an error response.
    #[error("bank error {message}")]
    BankError {
        /// Original classified feedback; normal bank rejection text is printable.
        message: FeedbackMessage,
        /// All entries in transmission order, including the reported error.
        feedback: Vec<Feedback>,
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
    /// Compatibility diagnostics for the current dialog.
    feedback_warnings: crate::diagnostics::FeedbackWarnings,
    /// Whether a nonconforming inbound `HNVSK` profile has been reported.
    warned_reply_profile: bool,
    /// Negotiated two-step function for an optional bank signature.
    signature_function: Option<String>,
    /// Outstanding low-level initialization, including cached-ID logins.
    pending_init: Option<init::Pending>,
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
            pending_init: None,
            signature_function: None,
            feedback_warnings: Default::default(),
            warned_reply_profile: false,
            sequencer: Sequencer::new(),
        }
    }

    /// Clears dialog-local state after discovery or synchronization.
    pub(crate) fn restart(&mut self) {
        self.dialog_id = "0".into();
        self.feedback_warnings = Default::default();
        self.warned_reply_profile = false;
        self.signature_function = None;
        self.sequencer = Sequencer::new();
        self.pending_init = None;
    }

    /// Returns the number that will identify the next customer message.
    pub(crate) fn message_number(&self) -> u32 {
        self.sequencer.message_number()
    }

    /// Returns the configured bank code for validating bank parameters.
    pub(crate) fn bank_code(&self) -> &str {
        &self.bank_code
    }

    /// Returns the configured user ID for validating user parameters.
    pub(crate) fn user_id(&self) -> &str {
        &self.user_id
    }

    /// Returns the identifier assigned to this dialog.
    pub(crate) fn id(&self) -> &str {
        &self.dialog_id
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
        let (mut msg, settings) = self.identification_builder(req, 0)?;
        let pending = init::Pending {
            settings,
            sync: self.append_sync(&mut msg)?,
        };
        let message = self.wrap(msg, rng, now)?;
        self.pending_init = Some(pending);
        Ok((Handle::new(pending.references().collect()), message))
    }

    /// Starts identification without appending any security or sync job.
    pub(crate) fn identification_builder(
        &self,
        req: &InitRequest,
        bpd_version: u16,
    ) -> Result<(MessageBuilder, u16), WriteError> {
        let mut msg = MessageBuilder::new();
        msg.push(Hkidn2::new(
            &self.bank_code,
            &self.user_id,
            self.system_id_str(),
        ))?;
        let settings_reference = msg.push(Hkvvb3 {
            bpd: bpd_version,
            ..Hkvvb3::new(req.product_id(), req.product_version())
        })?;
        Ok((msg, settings_reference))
    }

    /// Appends system ID synchronization when no ID is available.
    pub(crate) fn append_sync(&self, msg: &mut MessageBuilder) -> Result<Option<u16>, WriteError> {
        self.system_id
            .is_none()
            .then(|| msg.push(Hksyn3::new_system_id()))
            .transpose()
    }

    /// Adopts exactly one system ID bound to an authorized sync request.
    pub(crate) fn accept_sync(
        &mut self,
        response: &Responses,
        reference: u16,
    ) -> Result<(), DialogError> {
        let (_, id) = init::assigned_id(response.raw())?
            .filter(|(order, _)| *order == reference)
            .ok_or(DialogError::MissingSegment("HISYN system ID"))?;
        self.system_id = Some(id);
        Ok(())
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
        self.render(msg, rng, now, "999", None)
    }

    /// Records the selected method for checking the bank's signature header.
    pub(crate) fn wrap_with_auth<R: Rng>(
        &mut self,
        msg: MessageBuilder,
        rng: &mut R,
        now: &jiff::Zoned,
        function: &str,
        tan: Option<&str>,
    ) -> Result<Secret<Message>, WriteError> {
        let message = self.render(msg, rng, now, function, tan)?;
        self.signature_function = (function != "999").then(|| function.to_owned());
        Ok(message)
    }

    /// Signs an order using the negotiated PIN/TAN method.
    fn render<R: Rng>(
        &self,
        msg: MessageBuilder,
        rng: &mut R,
        now: &jiff::Zoned,
        function: &str,
        tan: Option<&str>,
    ) -> Result<Secret<Message>, WriteError> {
        let datetime = now.datetime();
        let msg_num = u16::try_from(self.sequencer.message_number())
            .map_err(|_| WriteError::InvalidField("Nachrichtennummer"))?;
        let security_reference = format!("{}", rng.random_range(1..100_000_000_000_000u64));
        let system_id = self.system_id_str();

        // Inner: HNSHK(2) + business segments + HNSHA
        let mut inner = Vec::new();
        let mut hnshk = Hnshk4::one_step(
            SIGNATURE_HEADER,
            &security_reference,
            self.sequencer.security_ref_number,
            &self.bank_code,
            &self.user_id,
            system_id,
            datetime,
        );
        if function != "999" {
            hnshk.inner.profile.version = 2;
            hnshk.inner.function = function.into();
        }
        hnshk.write_to(&mut MessageWriter::new(&mut inner))?;
        inner.extend(msg.payload);

        let hnsha_seg_num = msg.next_seg_num;
        let hnsha = match tan {
            Some(tan) => {
                Hnsha2::with_tan(hnsha_seg_num, &security_reference, self.pin.reveal(), tan)
            }
            None => Hnsha2::pin_only(hnsha_seg_num, &security_reference, self.pin.reveal()),
        };
        hnsha.write_to(&mut MessageWriter::new(&mut inner))?;
        let hnhbs_seg_num = hnsha_seg_num + 1;

        // Outer: HNVSK(998) + HNVSD(999, inner) + HNHBS
        let mut body = Vec::new();
        let mut hnvsk = Hnvsk3::pin_tan(&self.bank_code, &self.user_id, system_id, datetime);
        if function != "999" {
            hnvsk.inner.profile.version = 2;
        }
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

        tracing::debug!(
            message_number = msg_num,
            business_segments = hnsha_seg_num - 3,
            wire_bytes = bytes.len(),
            "wrapped signed FinTS message"
        );
        Ok(Secret::new(Message(bytes)))
    }

    /// Checks optional PIN/TAN signature framing, not cryptographic authenticity.
    fn validate_signature(
        &self,
        segments: &[ParsedSegment],
        profile: u16,
    ) -> Result<(), DialogError> {
        let body = match segments {
            [first, body @ .., last]
                if first.seg_type() == Hnshk4::TYPE && last.seg_type() == Hnsha2::TYPE =>
            {
                let header = first
                    .decode_as::<Hnshk4>()
                    .map_err(DialogError::InvalidEnvelope)?;
                let trailer = last
                    .decode_as::<Hnsha2>()
                    .map_err(DialogError::InvalidEnvelope)?;
                if header.profile.method != "PIN"
                    || header.profile.version != u32::from(profile)
                    || self
                        .signature_function
                        .as_ref()
                        .is_some_and(|f| f != &header.function)
                    || header.control_reference != trailer.control_reference
                    || trailer.authentication != Authentication::NoInlineAuthentication
                {
                    return Err(DialogError::InconsistentFrame);
                }
                body
            }
            _ => segments,
        };
        if body
            .iter()
            .any(|s| matches!(s.seg_type(), Hnshk4::TYPE | Hnsha2::TYPE))
        {
            return Err(DialogError::InconsistentFrame);
        }
        Ok(())
    }

    /// Handles a response from the bank, returning parsed responses.
    ///
    /// Commits the IDs and advances the counters only after an accepted reply.
    /// Bank rejections remain available for inspection in [`Responses`].
    pub fn handle(&mut self, data: &[u8]) -> Result<Responses, DialogError> {
        self.handle_profile(data, 1)
    }

    /// Validates a bank response for the given request signature profile.
    pub(crate) fn handle_profile(
        &mut self,
        data: &[u8],
        profile: u16,
    ) -> Result<Responses, DialogError> {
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
            || u32::from(header.message_number) != self.sequencer.message_number()
            || (self.dialog_id != "0" && header.dialog_id != self.dialog_id)
            || header.reference.as_ref().is_none_or(|r| {
                r.dialog_id != header.dialog_id || r.message_number != header.message_number
            })
        {
            return Err(DialogError::InconsistentFrame);
        }
        let payload = outer_segments.iter().find(|s| s.seg_type() == Hnvsd1::TYPE);
        let mut legacy_reply_profile = false;
        let segments = if let Some(payload) = payload {
            let container = payload
                .decode_as::<Hnvsd1>()
                .map_err(DialogError::InvalidContainer)?;
            let [_, key, _, _] = outer_segments.as_slice() else {
                return Err(DialogError::InconsistentFrame);
            };
            let key = key
                .decode_as::<Hnvsk3>()
                .map_err(DialogError::InvalidContainer)?;
            // PIN/TAN B.9.1 specifies PIN:2 for a two-step dialog, but some
            // banks use PIN:1 on its plaintext reply container (B.9.8). This
            // header does not select the request's signature or TAN mechanism.
            if key.profile.method != "PIN"
                || !matches!((profile, key.profile.version), (1, 1) | (2, 1 | 2))
                || key.function != "998"
                || key.compression != "0"
                || outer_segments[2].seg_type() != Hnvsd1::TYPE
            {
                return Err(DialogError::InconsistentFrame);
            }
            legacy_reply_profile = profile == 2 && key.profile.version == 1;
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

        if segments.len() > 995
            || segments
                .iter()
                .enumerate()
                .any(|(i, s)| usize::from(s.seg_num()) != i + 2)
            || usize::from(outer_segments.last().expect("validated trailer").seg_num())
                != segments.len() + 2
        {
            return Err(DialogError::InconsistentFrame);
        }
        self.validate_signature(&segments, profile)?;
        let mut global_codes = Vec::new();
        let mut by_reference: HashMap<u16, ResponseSegments> = HashMap::new();
        let mut unref_segments = Vec::new();

        // Process each segment
        for seg in segments.iter().cloned() {
            if self.pending_init.is_some_and(|init| !init.accepts(&seg)) {
                return Err(DialogError::InconsistentFrame);
            }
            match seg.seg_type() {
                "HNVSK" | "HNVSD" | "HNHBK" | "HNHBS" => {
                    return Err(DialogError::InconsistentFrame);
                }
                Hirmg2::TYPE => {
                    if !global_codes.is_empty() {
                        return Err(DialogError::InconsistentFrame);
                    }
                    let feedback = seg
                        .decode_as::<Hirmg2>()
                        .map_err(DialogError::InvalidFeedback)?;
                    global_codes.extend(feedback.entries.into_iter().map(ResponseCode::from));
                }
                Hirms2::TYPE => {
                    let feedback = seg
                        .decode_as::<Hirms2>()
                        .map_err(DialogError::InvalidFeedback)?;
                    let response = by_reference
                        .entry(feedback.reference)
                        .or_insert_with(ResponseSegments::new);
                    if !response.codes.is_empty() {
                        return Err(DialogError::InconsistentFrame);
                    }
                    let scope = Scope::Segment(feedback.reference);
                    response.codes.extend(
                        feedback
                            .entries
                            .into_iter()
                            .map(|entry| ResponseCode::from(Feedback { scope, entry })),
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
        let accepted = !global_error && !by_reference.values().any(ResponseSegments::has_error);
        let response = Responses {
            init: self.pending_init,
            raw: segments,
            global_codes,
            by_reference,
            unref_segments,
        };
        for (_, code) in response.feedback() {
            self.feedback_warnings.observe(code.message.code());
        }
        if accepted {
            if header.dialog_id == "0" {
                return Err(DialogError::InconsistentFrame);
            }
            if let Some(reference) = self.pending_init.and_then(|pending| pending.sync) {
                self.accept_sync(&response, reference)?;
            }
            self.pending_init = None;
            self.dialog_id = header.dialog_id;
            self.sequencer.advance();
        }

        if legacy_reply_profile && !self.warned_reply_profile {
            tracing::warn!(
                "Nonconforming HNVSK profile: received PIN:1 in a PIN:2 dialog; retaining negotiated PIN:2 (FinTS PIN/TAN B.9.1)"
            );
            self.warned_reply_profile = true;
        }
        tracing::debug!(
            message_number = header.message_number,
            outer_segments = outer_segments.len(),
            response_segments = response.raw.len(),
            accepted,
            "handled FinTS response"
        );
        if tracing::enabled!(tracing::Level::DEBUG) {
            for (reference, code) in response.feedback() {
                tracing::debug!(reference, code = code.message.code(), severity = ?code.severity,
                    parameter_count = code.parameters.len(), "FinTS response status");
            }
        }
        Ok(response)
    }
}
