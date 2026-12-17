//! Stateful async PIN/TAN client for one FinTS dialog.
//!
//! [`Client::login`] returns a [`login::LoginStep`]. Once you reach
//! [`login::LoginStep::Ready`], you can iterate over the shared account
//! snapshot while making requests on the client.
//!
//! For business calls, use
//! `client.balance(&id).await?` to run unattended or
//! `client.balance(&id).start().await?` to handle [`operation::Step`]s.
//! Choose before submitting: a challenge cannot be recovered by retrying.
//!
//! Bank authorization and customer decisions are separate. For example,
//! [`Client::enroll_statements`] can return a review of the bank's terms.
//! Calling `decide` on that review submits a declaration, which can itself
//! require approval.

pub mod auth;
pub mod balance;
pub mod capabilities;
mod confirmation;
pub mod debits;
pub mod investments;
pub mod login;
pub mod operation;
pub mod other;
mod pages;
pub mod payments;
pub mod services;
mod session;
#[cfg(test)]
mod session_tests;
pub mod statements;

use std::sync::Arc;

use auth::{AuthError, integration::Authorization};
use capabilities::{Capabilities, CapabilityError};

use crate::{
    dialog::{Dialog, DialogError, request::ResponseCode},
    field::administration::feedback::Feedback,
    segments::DecodeError,
    transport::Transport,
    wire::writer::WriteError,
};

/// Returns the current German banking time for client-side validation.
fn banking_now() -> Result<jiff::Zoned, Error> {
    jiff::Timestamp::now()
        .in_tz("Europe/Berlin")
        .map_err(|_| Error::Protocol("bank timezone unavailable"))
}

/// Describes a local preflight failure, transport uncertainty or bank response.
///
/// An error after submission does not establish that the bank did nothing.
/// Reconcile the outcome before issuing another order; no variant requests a
/// retry.
#[derive(thiserror::Error)]
pub enum Error {
    /// A method is unavailable in this stage of the dialog.
    #[error("operation unavailable in the current dialog state")]
    State,
    /// An exchange or continuation was abandoned or its result was uncertain.
    #[error(
        "FinTS client poisoned; start a new dialog and verify outstanding orders before resubmitting"
    )]
    Poisoned,
    /// The bank explicitly cancelled the challenged order instead of executing it.
    #[error("bank confirmed cancellation of the order")]
    OrderCancelled,
    /// Local values could not be represented on the wire.
    #[error("cannot encode FinTS request: {0}")]
    Write(#[from] WriteError),
    /// Delivery or execution is unknown; the request must not be replayed.
    #[error("transport failed; request outcome unknown")]
    Transport(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The bank rejected the request or returned an invalid envelope.
    #[error("{0}")]
    Dialog(#[from] DialogError),
    /// A response segment violates its advertised schema.
    #[error("invalid response segment: {0}")]
    Decode(#[from] DecodeError),
    /// A reply did not satisfy an operation's contract.
    #[error("invalid FinTS exchange: {0}")]
    Protocol(&'static str),
    /// No supported workflow exists for these parameters.
    #[error("unsupported operation: {0}")]
    Unsupported(&'static str),
    /// User permissions prohibit the operation or the bank denied authority.
    #[error("operation not allowed{}", bank_codes(.feedback))]
    NotAllowed {
        /// Bank feedback, empty for a local permission decision.
        feedback: Vec<Feedback>,
    },
    /// No mutually supported version or bank-advertised layout is available.
    #[error("operation not supported{}", bank_codes(.feedback))]
    NotSupported {
        /// Bank feedback, empty for a local capability decision.
        feedback: Vec<Feedback>,
    },
    /// The bank rejected the request for a reason not classified locally.
    #[error("bank rejected request{}", bank_codes(.feedback))]
    BankRejected {
        /// All feedback from the rejecting reply, in transmission order.
        feedback: Vec<Feedback>,
    },
    /// The outcome is partial or ambiguous and must be reconciled, not retried.
    #[error("unconfirmed order outcome; do not resubmit{}", bank_codes(.feedback))]
    Unconfirmed {
        /// Feedback from the ambiguous response or order receipt.
        feedback: Vec<Feedback>,
    },
    /// Bank parameters are ambiguous or require capabilities not implemented.
    #[error("{0}")]
    Capability(#[source] CapabilityError),
    /// A rejected `HKVPA` may mean that the bank already executed the transfer.
    /// Retains the identifiers of the submission for reconciliation, not replay.
    #[error(
        "payee confirmation failed; payment may already have executed; do not resubmit{}", bank_codes(.feedback)
    )]
    PayeeConfirmationUncertain {
        /// Feedback from the failed confirmation, not a payment disposition.
        feedback: Vec<Feedback>,
        /// Bank dialog identifier, excluded from error messages.
        dialog: sec::Secret<String>,
        /// Customer message containing the confirmation.
        message: u32,
        /// Original payment segment within that message.
        payment: u16,
    },
    /// The bank returned a payee check requiring review. Display notices as
    /// untrusted text. No override or approval was sent.
    #[error("payee verification requires review; no approval sent")]
    PayeeReview {
        /// Bank-reported status for display only, not a validated match.
        status: Option<crate::field::extensions::vop::result::ResultCode>,
        /// Untrusted text for the customer, excluded from error messages.
        disclosure: Option<sec::Secret<String>>,
        /// Legal notices from a validated report, excluded from error messages.
        group_notices: sec::Secret<Vec<String>>,
    },
    /// Authorization failed or could not be completed safely.
    #[error("{0}")]
    Authorization(#[from] AuthError),
}

/// Formats codes without putting bank text or parameters in diagnostics.
fn bank_codes(feedback: &[Feedback]) -> String {
    if feedback.is_empty() {
        return String::new();
    }
    let codes = feedback
        .iter()
        .map(|f| f.entry.message.code())
        .collect::<Vec<_>>();
    format!(" (bank codes: {})", codes.join(", "))
}

impl Error {
    /// Returns the bank feedback attached to this error, in transmission order.
    ///
    /// Entries may include private text, credentials and continuation tokens.
    /// For [`DialogError::InvalidReferences`], the scopes are unverified.
    /// An empty slice means no feedback is attached, not that an order failed.
    ///
    /// ```
    /// use finster::client::Error;
    ///
    /// fn show_bank_messages(error: &Error) {
    ///     for feedback in error.feedback() {
    ///         let message = &feedback.entry.message;
    ///         if let Some(text) = message.text() {
    ///             eprintln!("{}: {text:?}", message.code());
    ///         }
    ///     }
    /// }
    /// ```
    pub fn feedback(&self) -> &[Feedback] {
        match self {
            Self::NotAllowed { feedback }
            | Self::NotSupported { feedback }
            | Self::BankRejected { feedback }
            | Self::Unconfirmed { feedback }
            | Self::PayeeConfirmationUncertain { feedback, .. }
            | Self::Dialog(
                DialogError::BankError { feedback, .. }
                | DialogError::InvalidReferences { feedback },
            ) => feedback,
            _ => &[],
        }
    }

    /// Preserves the scoped feedback from an inconclusive order receipt.
    fn unconfirmed(codes: &[ResponseCode]) -> Self {
        Self::Unconfirmed {
            feedback: codes.iter().map(Feedback::from).collect(),
        }
    }
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // A caller-supplied transport error may contain request credentials.
        std::fmt::Display::fmt(self, f)
    }
}

impl From<CapabilityError> for Error {
    fn from(error: CapabilityError) -> Self {
        match error {
            CapabilityError::Forbidden => Self::NotAllowed {
                feedback: Vec::new(),
            },
            CapabilityError::Unsupported => Self::NotSupported {
                feedback: Vec::new(),
            },
            other => Self::Capability(other),
        }
    }
}

/// Receives the feedback from a single bank reply without driving the dialog.
type FeedbackHandler = dyn Fn(&[Feedback]) + Send + Sync;

/// Owns the transport, credentials, counters, parameters and authorization state.
///
/// A client is single-use. After closing or losing a reply, create a new
/// client rather than retrying an order with an uncertain outcome.
pub struct Client<T: Transport> {
    /// Transport bound to the bank endpoint.
    transport: T,
    /// Wire envelope, credentials and sequence numbers.
    dialog: Dialog,
    /// Bank and customer parameter snapshot from this initialization.
    capabilities: Arc<Capabilities>,
    /// PIN/TAN method and medium bound to this dialog.
    auth: Authorization,
    /// Tracks dialog state and hands challenges to the current operation.
    steps: operation::Steps,
    /// Optional observer for intermediate and final bank replies.
    feedback_handler: Option<Box<FeedbackHandler>>,
}

impl<T: Transport> std::fmt::Debug for Client<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("state", &self.steps.state())
            .finish_non_exhaustive()
    }
}
