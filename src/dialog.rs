//! Dialog state machine for FinTS communication.
//!
//! A [`Dialog`] manages the lifecycle of a FinTS session: initialization, business requests, and
//! termination. Create one using [`Dialog::builder()`], which returns a [`DialogBuilder`]. Call
//! [`DialogBuilder::initialize()`] to get the first message and the dialog instance.
//!
//! # Example
//!
//! ```
//! use finster::dialog::{BankCode, Dialog, UserId};
//! use sec::Secret;
//!
//! let (init_msg, mut dialog) = Dialog::builder(
//!     BankCode::new("12345678"),
//!     UserId::new("myuser"),
//!     Secret::new("mypin".to_owned()),
//! ).initialize();
//!
//! // init_msg is ready to POST to the bank endpoint (after base64 encoding)
//! assert!(init_msg.starts_with(b"HNHBK:1:3+"));
//! ```

use sec::Secret;
use thiserror::Error;

use crate::{
    PRODUCT_ID, parse_message,
    segments::{
        Segment, hkidn::Hkidn, hksyn::Hksyn, hkvvb::Hkvvb, hnhbk::Hnhbk, hnhbs::Hnhbs,
        hnsha::Hnsha, hnshk::Hnshk, hnvsd::Hnvsd, hnvsk::Hnvsk,
    },
    wire::{MessageWriter, ParseError, ParsedSegment},
};

/// Bank code (BLZ) newtype.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BankCode(String);

impl BankCode {
    /// Creates a new bank code.
    pub fn new<I: Into<String>>(code: I) -> Self {
        Self(code.into())
    }

    /// Returns the bank code as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// User identifier newtype.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserId(String);

impl UserId {
    /// Creates a new user identifier.
    pub fn new<I: Into<String>>(id: I) -> Self {
        Self(id.into())
    }

    /// Returns the user ID as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Builder for creating a [`Dialog`].
pub struct DialogBuilder {
    bank_code: BankCode,
    user_id: UserId,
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
    pub fn initialize(self) -> (Vec<u8>, Dialog) {
        let product_id = self.product_id.unwrap_or_else(|| PRODUCT_ID.to_owned());

        let mut dialog = Dialog {
            bank_code: self.bank_code,
            user_id: self.user_id,
            pin: self.pin,
            product_id,
            system_id: self.system_id,
            dialog_id: "0".to_owned(),
            message_number: 1,
            security_ref_number: 1,
            state: State::AwaitingInit,
        };

        let init_msg = dialog.build_init_message();
        (init_msg, dialog)
    }
}

/// Internal dialog state.
#[derive(Clone, Debug, Eq, PartialEq)]
enum State {
    /// Awaiting response to initialization message.
    AwaitingInit,
    /// Dialog initialized, ready for business requests.
    Ready,
    /// Awaiting response to a business request.
    AwaitingResponse,
    /// Dialog has ended.
    Ended,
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
}

/// Errors that can occur during dialog processing.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum DialogError {
    /// Response parsing failed.
    #[error("parse error: {0}")]
    Parse(#[source] ParseError),

    /// Dialog is in wrong state for this operation.
    #[error("invalid state for operation")]
    InvalidState,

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

/// FinTS dialog state machine.
///
/// Manages message sequencing, dialog IDs, and state transitions. Create via
/// [`Dialog::builder()`].
pub struct Dialog {
    bank_code: BankCode,
    user_id: UserId,
    pin: Secret<String>,
    product_id: String,
    system_id: Option<String>,
    dialog_id: String,
    message_number: u32,
    security_ref_number: u32,
    state: State,
}

impl Dialog {
    /// Creates a new dialog builder with required credentials.
    pub fn builder(bank_code: BankCode, user_id: UserId, pin: Secret<String>) -> DialogBuilder {
        DialogBuilder {
            bank_code,
            user_id,
            pin,
            product_id: None,
            system_id: None,
        }
    }

    /// Returns the current system ID, if known.
    pub fn system_id(&self) -> Option<&str> {
        self.system_id.as_deref()
    }

    /// Handles a response from the bank.
    pub fn handle(&mut self, data: &[u8]) -> Result<Output, DialogError> {
        let segments = parse_message(data)?;

        match self.state {
            State::AwaitingInit => self.handle_init_response(&segments),
            State::AwaitingResponse => {
                todo!("handle business response")
            }
            State::Ready | State::Ended => Err(DialogError::InvalidState),
        }
    }

    /// Builds the initialization message.
    fn build_init_message(&mut self) -> Vec<u8> {
        let now = jiff::Zoned::now();
        let datetime = now.datetime();
        let security_reference = format!("{}", now.timestamp().as_millisecond() % 100_000_000);
        let system_id_str = self.system_id.as_deref().unwrap_or("0");

        // Inner segments: HNSHK + HKIDN + HKVVB + [HKSYN] + HNSHA
        let mut seg_num = 2u16;

        let hnshk = Hnshk::one_step(
            seg_num,
            &security_reference,
            self.security_ref_number,
            self.bank_code.as_str(),
            self.user_id.as_str(),
            system_id_str,
            datetime,
        );
        seg_num += 1;

        let hkidn = Hkidn::new(
            seg_num,
            self.bank_code.as_str(),
            self.user_id.as_str(),
            system_id_str,
        );
        seg_num += 1;

        let hkvvb = Hkvvb::new(seg_num, &self.product_id, "1.0.0");
        seg_num += 1;

        let hksyn = if self.system_id.is_none() {
            let s = Hksyn::new_system_id(seg_num);
            seg_num += 1;
            Some(s)
        } else {
            None
        };

        let hnsha = Hnsha::pin_only(seg_num, &security_reference, self.pin.reveal());
        seg_num += 1;

        let mut inner = Vec::new();
        {
            let mut inner_msg = MessageWriter::new(&mut inner);
            hnshk.write_to(&mut inner_msg);
            hkidn.write_to(&mut inner_msg);
            hkvvb.write_to(&mut inner_msg);
            if let Some(ref hksyn) = hksyn {
                hksyn.write_to(&mut inner_msg);
            }
            hnsha.write_to(&mut inner_msg);
        }

        // Outer segments: HNVSK + HNVSD + HNHBS
        let hnvsk = Hnvsk::pin_tan(
            self.bank_code.as_str(),
            self.user_id.as_str(),
            system_id_str,
            datetime,
        );
        let hnvsd = Hnvsd::new(999, inner);
        let hnhbs = Segment::new(seg_num, Hnhbs::new(self.message_number as u16));

        let mut body = Vec::new();
        {
            let mut body_msg = MessageWriter::new(&mut body);
            hnvsk.write_to(&mut body_msg);
            hnvsd.write_to(&mut body_msg);
            hnhbs.write_to(&mut body_msg);
        }

        // Header: HNHBK
        let hnhbk = Hnhbk::new(&self.dialog_id, self.message_number as u16, body.len());

        let mut message = Vec::new();
        {
            let mut msg = MessageWriter::new(&mut message);
            hnhbk.write_to(&mut msg);
        }
        message.extend(body);

        message
    }

    /// Handles the init response.
    fn handle_init_response(&mut self, segments: &[ParsedSegment]) -> Result<Output, DialogError> {
        // Extract dialog_id from HNHBK
        let hnhbk = segments
            .iter()
            .find(|s| s.seg_type() == "HNHBK")
            .ok_or(DialogError::MissingSegment("HNHBK"))?;

        if let Some(dialog_id) = hnhbk.de(1, 0) {
            self.dialog_id = String::from_utf8_lossy(dialog_id).into_owned();
        }

        // Check HIRMG/HIRMS for errors
        for seg in segments
            .iter()
            .filter(|s| s.seg_type() == "HIRMG" || s.seg_type() == "HIRMS")
        {
            self.check_response_segment(seg)?;
        }

        // Extract system_id from HISYN if we requested one
        if self.system_id.is_none() {
            if let Some(hisyn) = segments.iter().find(|s| s.seg_type() == "HISYN") {
                if let Some(sys_id) = hisyn.de(0, 0) {
                    self.system_id = Some(String::from_utf8_lossy(sys_id).into_owned());
                }
            }
        }

        // Extract bank name from HIBPA if present
        let bank_name = segments
            .iter()
            .find(|s| s.seg_type() == "HIBPA")
            .and_then(|s| s.de(1, 0))
            .map(|b| String::from_utf8_lossy(b).into_owned());

        self.state = State::Ready;
        self.message_number += 1;

        Ok(Output::Initialized {
            system_id: self.system_id.clone().unwrap_or_else(|| "0".to_owned()),
            bank_name,
        })
    }

    /// Checks a response segment for errors.
    fn check_response_segment(&self, seg: &ParsedSegment) -> Result<(), DialogError> {
        // Response segments contain DEGs with code:ref:text format
        // We iterate through all DEGs looking for error codes (9xxx)
        let mut deg_idx = 0;
        while let Some(code_bytes) = seg.de(deg_idx, 0) {
            let code = String::from_utf8_lossy(code_bytes);
            if code.starts_with('9') {
                let message = seg
                    .de(deg_idx, 2)
                    .map(|b| String::from_utf8_lossy(b).into_owned())
                    .unwrap_or_default();
                return Err(DialogError::BankError {
                    code: code.into_owned(),
                    message,
                });
            }
            deg_idx += 1;
        }
        Ok(())
    }
}
