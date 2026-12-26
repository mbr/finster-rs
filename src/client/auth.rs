//! Single-authorization, same-dialog PIN/TAN process variant 2 (Security PIN/TAN B.4.2).
//!
//! [`integration::Authorization`] pins the security function for a dialog.
//! Login yields device selection and approval to the caller. For business
//! orders, [`super::operation::Operation::start`] yields each approval step.
//! Interactive methods require a single numeric or ASCII alphanumeric TAN;
//! decoupled methods require a manual confirmation for each status query
//! unless the bank explicitly permits automated polling. The client honors
//! the bank's delays and query limit. If the bank sets no limit, the caller
//! decides when to stop polling. The order itself is never retried.
//!
//! Hash-first, multi-signature, cross-dialog and push flows are
//! not implemented. SMS billing account selection and bidirectional reader
//! answers are also unsupported. A bank correction
//! or other unhandled warning cannot be accepted by supplying a TAN.

pub(super) mod init;
pub mod integration;
mod reply;
#[cfg(test)]
mod tests;

use std::time::Duration;

use reply::Reply;
use sec::Secret;
use thiserror::Error;

use crate::{
    dialog::MessageBuilder,
    field::{
        administration::feedback::FeedbackEntry,
        security::{
            params::Method,
            tan::{ChallengeDetails, OrderDetails, Process},
        },
    },
    segments::{
        DecodeError,
        hk::{Hktan6, Hktan7},
    },
    wire::{ParsedSegment, writer::WriteError},
};

/// Rejects challenge feedback on a message sent without HKTAN.
pub(crate) fn check_unchallenged(segments: &[ParsedSegment]) -> Result<(), AuthError> {
    reply::check_unchallenged(segments)
}

/// Explains why authorization could not safely proceed. Never includes challenge data.
#[derive(Debug, Error)]
pub enum AuthError {
    /// No permitted method meets the job requirements.
    #[error("no permitted PIN/TAN method available")]
    NoMethod,
    /// No unique matching active TAN medium could be selected.
    #[error("a unique active TAN medium must be selected by the caller")]
    MediumSelectionRequired {
        /// Eligible names, kept out of diagnostic output.
        candidates: Vec<Secret<String>>,
    },
    /// An unattended operation encountered a bank challenge after submission.
    #[error("approval required; order outcome unknown; do not resubmit")]
    InteractionRequired,
    /// Bank parameters require an unimplemented mechanism.
    #[error("unsupported PIN/TAN method: {0}")]
    Unsupported(&'static str),
    /// A required challenge or acknowledgment is absent, inconsistent or ambiguous.
    #[error("inconsistent PIN/TAN response: {0}")]
    Unexpected(&'static str),
    /// A bank feedback code precludes the next step.
    #[error("authorization stopped by bank feedback {0:04}")]
    Feedback(u16),
    /// The caller did not provide the advertised TAN format.
    #[error("missing, unexpected or invalid TAN")]
    InvalidTan,
    /// The bank's status query limit is exhausted.
    #[error("bank's approval query limit reached; outcome unknown; do not resubmit")]
    PollLimit,
    /// A caller's deadline expired before bank confirmation.
    #[error("approval timed out; order outcome unknown; do not resubmit")]
    PollTimeout,
    /// A bank payload could not be decoded.
    #[error("invalid authorization payload")]
    Decode(#[source] DecodeError),
    /// An authorization request could not be serialized.
    #[error("cannot encode authorization request")]
    Encode(#[source] WriteError),
}

/// Supported credential or status-query requirements.
#[derive(Debug)]
enum Mode {
    /// TAN format and maximum length advertised by the bank.
    Interactive { numeric: bool, length: usize },
    /// Status queries with bank-specified delays and an optional limit.
    Decoupled {
        /// Whether the bank explicitly permits timed queries.
        automated: bool,
        /// Maximum queries per authorization, or zero for unlimited.
        limit: u16,
        /// Minimum delay before the first query in seconds.
        first: u16,
        /// Minimum delay before subsequent queries in seconds.
        retry: u16,
    },
}

/// Tracks one original order and at most one bank order reference.
#[derive(Debug)]
pub(super) struct AuthFlow {
    /// Negotiated HKTAN/HITAN version.
    pub(super) version: u16,
    /// Advertised credential requirements.
    mode: Mode,
    /// Whether the pinned method permits order cancellation with a TAN.
    cancellation: bool,
    /// Verified designation used only in the first HKTAN.
    medium: Option<Secret<String>>,
    /// Without an active-medium count the bank must name the device in process 4.
    bank_names_medium: bool,
    /// Bound reference after the initial response.
    reference: Option<Secret<String>>,
    /// Original protected text, independent of subsequent status instructions.
    challenge: Option<Secret<String>>,
    /// Number of already submitted status queries.
    polls: u16,
}

/// Result of validating a whole bank response, including all feedback codes.
#[derive(Debug)]
pub(super) enum AuthOutcome {
    /// No more authorization steps; business feedback must still be checked.
    Complete,
    /// The next message must contain only an authorization continuation.
    Challenge(Pending),
}

/// Holds the display data and state needed to construct exactly one continuation.
#[derive(Debug)]
pub(super) struct Pending {
    /// Validated process state.
    flow: AuthFlow,
    /// Bank-supplied challenge.
    details: Box<ChallengeDetails>,
    /// A corrected order may only be cancelled, never approved.
    corrections: Vec<FeedbackEntry>,
}

/// Tests the medium designation requirement for HKTAN process 4.
fn needs_medium(method: &Method) -> bool {
    method.medium_name == 2 && method.active_media.is_some_and(|n| n > 1)
}

impl AuthFlow {
    /// Selects the supported subset of one advertised method.
    fn validate_method(version: u16, method: &Method) -> Result<Mode, AuthError> {
        if !matches!(version, 6 | 7) || method.process != 2 {
            return Err(AuthError::Unsupported(
                "requires variant 2 and HKTAN 6 or 7",
            ));
        }
        if method.sms_account == 2 || method.hhd_answer {
            return Err(AuthError::Unsupported(
                "requires SMS billing account or reader answer",
            ));
        }
        let mode = match (method.scheme.as_deref(), &method.input, &method.polling) {
            (Some("Decoupled"), None, Some(p)) if version == 7 => {
                Mode::Decoupled {
                    // HITANS field 25 governs manual *early* confirmation during
                    // automated polling, not a customer's ordinary status query.
                    automated: p.automated == Some(true),
                    limit: p.limit,
                    first: p.initial_delay,
                    retry: p.retry_delay,
                }
            }
            (Some("Decoupled" | "DecoupledPush"), _, _) => {
                return Err(AuthError::Unsupported(
                    "requires HKTAN 7 Decoupled status queries",
                ));
            }
            (None | Some("HHD" | "HHDUC" | "HHDOPT1" | "mobileTAN" | "App"), Some(t), None)
                if matches!(t.format, 1 | 2) && t.length > 0 =>
            {
                Mode::Interactive {
                    numeric: t.format == 1,
                    length: usize::from(t.length),
                }
            }
            _ => {
                return Err(AuthError::Unsupported(
                    "unknown TAN scheme or input requirements",
                ));
            }
        };
        Ok(mode)
    }

    /// Binds the negotiated mode and permitted designation before starting an order.
    fn new(
        version: u16,
        method: &Method,
        medium: Option<Secret<String>>,
    ) -> Result<Self, AuthError> {
        let mode = Self::validate_method(version, method)?;
        if needs_medium(method) && medium.is_none() {
            return Err(AuthError::Unexpected("missing required TAN medium"));
        }
        if method.medium_name == 0 && medium.is_some() {
            return Err(AuthError::Unexpected("TAN medium designation forbidden"));
        }
        Ok(Self {
            version,
            cancellation: method.cancellation && matches!(mode, Mode::Interactive { .. }),
            mode,
            medium,
            bank_names_medium: method.active_media.is_none(),
            reference: None,
            challenge: None,
            polls: 0,
        })
    }

    /// Appends process 4 after the segment being authorized, without a TAN.
    pub(super) fn start(
        &self,
        builder: &mut MessageBuilder,
        order_type: &str,
    ) -> Result<u16, AuthError> {
        self.push(
            builder,
            Process::Start,
            OrderDetails {
                order_type: Some(order_type.into()),
                medium: self.medium.clone(),
                ..Default::default()
            },
        )
    }

    /// Appends one HKTAN using the pinned method version.
    fn push(
        &self,
        builder: &mut MessageBuilder,
        process: Process,
        details: OrderDetails,
    ) -> Result<u16, AuthError> {
        match self.version {
            6 => builder.push(Hktan6 { process, details }),
            _ => builder.push(Hktan7 { process, details }),
        }
        .map_err(AuthError::Encode)
    }

    /// Checks the entire message before deciding whether to display anything or finish.
    pub(super) fn receive(
        self,
        segments: &[ParsedSegment],
        order_num: u16,
        hktan_num: u16,
    ) -> Result<AuthOutcome, AuthError> {
        self.receive_job(segments, order_num, hktan_num, None)
    }

    /// Recognizes job-specific terminal instructions only for the submitted job.
    fn receive_job(
        self,
        segments: &[ParsedSegment],
        order_num: u16,
        hktan_num: u16,
        job: Option<&str>,
    ) -> Result<AuthOutcome, AuthError> {
        let allow_cancellation = self.cancellation && self.reference.is_none();
        let reply = Reply::inspect(
            segments,
            self.version,
            order_num,
            hktan_num,
            allow_cancellation,
            job,
            None,
        )?;
        if reply.codes.parameter_correction {
            return Err(AuthError::Feedback(3020));
        }
        self.advance(reply)
    }

    /// Checks a personalized login with no sync order. Only an independently
    /// acknowledged, exempt login may carry an HKVVB correction with fresh UPD.
    fn receive_login(
        self,
        segments: &[ParsedSegment],
        hktan_num: u16,
        status: Option<init::LoginStatus>,
    ) -> Result<AuthOutcome, AuthError> {
        let reply = Reply::inspect(segments, self.version, 3, hktan_num, false, None, status)?;
        if reply.codes.parameter_correction
            && !(self.reference.is_none()
                && reply.codes.exempt
                && reply.codes.positive
                && reply.codes.upd_replaced
                && segments
                    .iter()
                    .any(|s| s.seg_type() == "HIUPA" && s.reference() == Some(4)))
        {
            return Err(AuthError::Feedback(3020));
        }
        self.advance(reply)
    }

    /// Allows omission, filler or the original text, never new approval media.
    fn terminal_echo(&self, details: &ChallengeDetails) -> bool {
        details.hhd_uc.is_none()
            && (details
                .challenge
                .as_ref()
                .is_none_or(|s| s.reveal() == "nochallenge")
                || details.challenge == self.challenge)
    }

    /// Applies the process and credential checks shared by all orders.
    fn advance(mut self, reply: Reply) -> Result<AuthOutcome, AuthError> {
        let Reply {
            process,
            mut details,
            codes,
        } = reply;
        // Continuing can signify acceptance of a bank correction (B.4.2).
        // Never ask for a TAN on warnings the caller cannot review.
        if (codes.terminal.is_some() || codes.processing)
            && ((self.reference.is_none() && !codes.exempt) || codes.pending)
        {
            return Err(AuthError::Unexpected("premature business feedback"));
        }
        if codes.consumed && (self.reference.is_none() || codes.pending) {
            return Err(AuthError::Unexpected(
                "credential acknowledgment before authorization",
            ));
        }
        let reference = details
            .order_reference
            .as_ref()
            .ok_or(AuthError::Unexpected("missing order reference"))?;
        let text = details.challenge.as_ref().map(|s| s.reveal().as_str());
        // An exempt inventory probe uses a filler designation, not a device.
        if !codes.exempt
            && process == Process::Start
            && self.bank_names_medium
            && details
                .medium
                .as_ref()
                .is_none_or(|name| name.reveal().trim().is_empty())
        {
            return Err(AuthError::Unexpected("missing bank-selected TAN medium"));
        }
        if !codes.exempt
            && let Some(reported) = &details.medium
        {
            match &self.medium {
                Some(selected) if selected != reported => {
                    return Err(AuthError::Unexpected("changed TAN medium"));
                }
                None => self.medium = Some(reported.clone()),
                _ => {}
            }
        }
        if let Some(expected) = &self.reference {
            if expected != reference {
                return Err(AuthError::Unexpected("changed order reference"));
            }
            let status = matches!(self.mode, Mode::Decoupled { .. });
            if codes.required
                || codes.decoupled
                || codes.exempt
                || process
                    != if status {
                        Process::Status
                    } else {
                        Process::Submit
                    }
            {
                return Err(AuthError::Unexpected("wrong continuation acknowledgment"));
            }
            if codes.pending && status {
                if matches!(self.mode, Mode::Decoupled { limit, .. } if limit != 0 && self.polls >= limit)
                {
                    return Err(AuthError::PollLimit);
                }
                if text == Some("nochallenge") {
                    details.challenge = None;
                }
                return Ok(AuthOutcome::Challenge(Pending {
                    flow: self,
                    details: Box::new(details),
                    corrections: Vec::new(),
                }));
            }
            if codes.pending
                || !(codes.positive || codes.terminal.is_some() || status && codes.login_approved)
                || !self.terminal_echo(&details)
            {
                return Err(AuthError::Unexpected("not a terminal acknowledgment"));
            }
            return Ok(AuthOutcome::Complete);
        }
        if process != Process::Start || codes.pending {
            return Err(AuthError::Unexpected("wrong initial process"));
        }
        if codes.exempt {
            if codes.required
                || codes.decoupled
                || reference.reveal() != "noref"
                || text != Some("nochallenge")
                || details.hhd_uc.is_some()
            {
                return Err(AuthError::Unexpected("invalid exemption"));
            }
            return Ok(AuthOutcome::Complete);
        }
        if reference.reveal() == "noref"
            || text.is_none_or(|s| s == "nochallenge" || s.trim().is_empty())
            || codes.decoupled != matches!(self.mode, Mode::Decoupled { .. })
            || !(codes.decoupled || codes.required)
        {
            return Err(AuthError::Unexpected("challenge and feedback disagree"));
        }
        self.reference = Some(reference.clone());
        Ok(AuthOutcome::Challenge(Pending {
            flow: self,
            details: Box::new(details),
            corrections: codes.corrections,
        }))
    }
}

/// Next flow, HKTAN segment number, and TAN for the signature trailer only.
type Continuation = (AuthFlow, u16, Option<Secret<String>>);

impl Pending {
    /// Returns the warnings that prohibit approval and permit only cancellation.
    pub(super) fn corrections(&self) -> &[FeedbackEntry] {
        &self.corrections
    }

    /// Whether this query needs explicit user confirmation.
    pub(super) fn manual(&self) -> bool {
        matches!(
            self.flow.mode,
            Mode::Decoupled {
                automated: false,
                ..
            }
        )
    }

    /// Returns protected display data without rendering bank-provided markup.
    pub(super) fn details(&self) -> &ChallengeDetails {
        &self.details
    }
    /// Returns whether approval happens on a separate channel.
    pub(super) fn decoupled(&self) -> bool {
        matches!(self.flow.mode, Mode::Decoupled { .. })
    }
    /// Returns the minimum time the caller must wait before sending this query.
    pub(super) fn delay(&self) -> Duration {
        Duration::from_secs(match self.flow.mode {
            Mode::Decoupled { first, retry, .. } => {
                u64::from(if self.flow.polls == 0 { first } else { retry })
            }
            _ => 0,
        })
    }
    /// Builds a standalone process 2 or S and never replays the original order.
    pub(super) fn resume(
        mut self,
        builder: &mut MessageBuilder,
        tan: Option<Secret<String>>,
    ) -> Result<Continuation, AuthError> {
        if self.flow.challenge.is_none() {
            self.flow.challenge = self.details.challenge.take();
        }
        let process = match self.flow.mode {
            Mode::Interactive { numeric, length } => {
                let value = tan.as_ref().ok_or(AuthError::InvalidTan)?.reveal();
                if value.is_empty()
                    || value.len() > length
                    || !value.bytes().all(|b| {
                        if numeric {
                            b.is_ascii_digit()
                        } else {
                            b.is_ascii_alphanumeric()
                        }
                    })
                {
                    return Err(AuthError::InvalidTan);
                }
                Process::Submit
            }
            Mode::Decoupled { .. } => {
                if tan.is_some() {
                    return Err(AuthError::InvalidTan);
                }
                self.flow.polls = self.flow.polls.saturating_add(1);
                Process::Status
            }
        };
        let n = self.flow.push(
            builder,
            process,
            OrderDetails {
                order_reference: self.flow.reference.clone(),
                further_tan: Some(false),
                cancel: (!self.corrections.is_empty()).then_some(true),
                ..Default::default()
            },
        )?;
        Ok((self.flow, n, tan))
    }
}
