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
    dialog::{Dialog, DialogError},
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
    #[error("operation not allowed (bank codes: {codes:?})")]
    NotAllowed {
        /// Feedback codes only; empty for a local UPD decision.
        codes: Vec<String>,
    },
    /// No mutually supported version or bank-advertised layout is available.
    #[error("operation not supported (bank codes: {codes:?})")]
    NotSupported {
        /// Feedback codes only; empty for local capability decisions.
        codes: Vec<String>,
    },
    /// The bank rejected the request for a reason not classified locally.
    #[error("bank rejected request: {codes:?}")]
    BankRejected {
        /// Received return codes without credential-bearing text or parameters.
        codes: Vec<String>,
        /// Bank explanations for invalid orders (`9210`), without parameters.
        /// May contain private data. Not included in `Display` or `Debug`.
        explanations: Vec<crate::field::administration::feedback::FeedbackMessage>,
    },
    /// The outcome is partial or ambiguous and must be reconciled, not retried.
    #[error("unconfirmed order outcome; do not resubmit (bank codes: {codes:?})")]
    Unconfirmed {
        /// Received feedback codes.
        codes: Vec<String>,
    },
    /// Bank parameters are ambiguous or require capabilities not implemented.
    #[error("{0}")]
    Capability(#[source] CapabilityError),
    /// A rejected `HKVPA` may mean that the bank already executed the transfer.
    /// Retains the identifiers of the submission for reconciliation, not replay.
    #[error(
        "payee confirmation failed; payment may already have executed; do not resubmit (bank codes: {codes:?})"
    )]
    PayeeConfirmationUncertain {
        /// Feedback codes without bank prose or parameters.
        codes: Vec<String>,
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

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // A caller-supplied transport error may contain request credentials.
        std::fmt::Display::fmt(self, f)
    }
}

impl From<CapabilityError> for Error {
    fn from(error: CapabilityError) -> Self {
        match error {
            CapabilityError::Forbidden => Self::NotAllowed { codes: Vec::new() },
            CapabilityError::Unsupported => Self::NotSupported { codes: Vec::new() },
            other => Self::Capability(other),
        }
    }
}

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
    /// Diagnostic codes only, never feedback text or parameters.
    rejection_feedback: Vec<(Option<u16>, String)>,
}

impl<T: Transport> std::fmt::Debug for Client<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("state", &self.steps.state())
            .finish_non_exhaustive()
    }
}
