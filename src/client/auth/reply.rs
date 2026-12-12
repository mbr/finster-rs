//! Correlates authorization feedback and the HITAN payload without depending on wire order.

use super::AuthError;
use crate::{
    field::{
        administration::feedback::FeedbackEntry,
        security::tan::{ChallengeDetails, Process},
    },
    segments::hi::{Hirmg2, Hirms2, Hitan6, Hitan7},
    wire::ParsedSegment,
};

/// Authorization-relevant feedback across the entire bank message.
#[derive(Default)]
pub(super) struct Codes {
    /// Corrections that may only be answered by an explicit cancellation.
    pub corrections: Vec<FeedbackEntry>,
    /// A TAN is required.
    pub required: bool,
    /// App-based approval was requested.
    pub decoupled: bool,
    /// Approval is still outstanding.
    pub pending: bool,
    /// SCA was explicitly waived.
    pub exempt: bool,
    /// Indicates the credential was consumed; does not establish order acceptance.
    pub consumed: bool,
    /// Continuation of business data is legal only after approval.
    pub paginated: bool,
    /// A terminal instruction to check the instant payment, not proof it settled.
    pub instant_follow_up: bool,
    /// A correction was reported at the potential HKVVB reference, not an ack.
    pub parameter_correction: bool,
    /// A user parameter replacement was announced on that same reference.
    pub upd_replaced: bool,
    /// The bank acknowledged the order or the HKTAN at segment scope.
    pub positive: bool,
}

/// Decodes all feedback groups; never parses untrusted bank display text.
fn feedback(s: &ParsedSegment) -> Result<Vec<FeedbackEntry>, AuthError> {
    match s.seg_type() {
        "HIRMS" => s.decode_as::<Hirms2>().map(|r| r.entries),
        "HIRMG" => s.decode_as::<Hirmg2>().map(|r| r.entries),
        _ => return Ok(Vec::new()),
    }
    .map_err(AuthError::Decode)
}

/// Parses the code and rejects fatal, unsupported and ambiguous security feedback.
fn code(entry: &FeedbackEntry) -> Result<u16, AuthError> {
    let n = entry
        .message
        .code()
        .parse()
        .map_err(|_| AuthError::Unexpected("malformed feedback code"))?;
    match n {
        31 | 3070..=3072 | 3900..=3999 if !matches!(n, 3913 | 3920 | 3955 | 3956) => {
            Err(AuthError::Feedback(n))
        }
        0..=1999 | 3000..=3999 => Ok(n),
        _ => Err(AuthError::Feedback(n)),
    }
}

/// Checks that a message without HKTAN did not initiate or defer authorization.
pub(super) fn check_unchallenged(segments: &[ParsedSegment]) -> Result<(), AuthError> {
    for s in segments {
        if s.seg_type() == "HITAN" {
            return Err(AuthError::Unexpected("unsolicited HITAN"));
        }
        for entry in feedback(s)? {
            let n = code(&entry)?;
            if matches!(n, 30 | 90 | 900 | 3020 | 3076 | 3913 | 3955 | 3956) {
                return Err(AuthError::Feedback(n));
            }
        }
    }
    Ok(())
}

/// One correlated HITAN accompanied by its controlling return codes.
pub(super) struct Reply {
    /// Acknowledged process step.
    pub process: Process,
    /// Bank-supplied reference, challenge, and metadata.
    pub details: ChallengeDetails,
    /// Controlling feedback collected independently of segment order.
    pub codes: Codes,
}

impl Reply {
    /// Requires a unique acknowledgment bound to the exact HKTAN.
    fn hitan(
        segments: &[ParsedSegment],
        version: u16,
        hktan: u16,
    ) -> Result<(Process, ChallengeDetails), AuthError> {
        let mut replies = segments.iter().filter(|s| s.seg_type() == "HITAN");
        let s = replies
            .next()
            .ok_or(AuthError::Unexpected("missing HITAN"))?;
        if replies.next().is_some() || s.reference() != Some(hktan) || s.version() != version {
            return Err(AuthError::Unexpected(
                "ambiguous HITAN version or segment reference",
            ));
        }
        match version {
            6 => s.decode_as::<Hitan6>().map(|r| (r.process, r.details)),
            _ => s.decode_as::<Hitan7>().map(|r| (r.process, r.details)),
        }
        .map_err(AuthError::Decode)
    }

    /// A cancellation must be confirmed explicitly, not merely authenticated.
    pub(super) fn check_cancellation(
        segments: &[ParsedSegment],
        flow: &super::AuthFlow,
        order: u16,
        hktan: u16,
        challenge: Option<&str>,
    ) -> Result<(), AuthError> {
        let (process, details) = Self::hitan(segments, flow.version, hktan)?;
        let echo = details.challenge.as_ref().map(|s| s.reveal().as_str());
        if process != Process::Submit
            || details.order_reference != flow.reference
            || details.medium.is_some() && details.medium != flow.medium
            || details.hhd_uc.is_some()
            || !matches!(echo, None | Some("nochallenge")) && echo != challenge
        {
            return Err(AuthError::Unexpected(
                "inconsistent cancellation acknowledgment",
            ));
        }
        let mut confirmed = false;
        for s in segments {
            if !matches!(
                s.seg_type(),
                "HIRMG" | "HIRMS" | "HITAN" | "HNSHK" | "HNSHA"
            ) {
                return Err(AuthError::Unexpected("unexpected data with cancellation"));
            }
            for entry in feedback(s)? {
                match (entry.message.code(), s.reference()) {
                    ("0010", None) => (),
                    ("0031", Some(n)) if n == order && !confirmed => confirmed = true,
                    _ => return Err(AuthError::Unexpected("conflicting cancellation feedback")),
                }
            }
        }
        if !confirmed {
            return Err(AuthError::Unexpected(
                "missing order cancellation acknowledgment",
            ));
        }
        Ok(())
    }

    /// Rejects missing, duplicate, stray or version-changing HITANs.
    pub fn inspect(
        segments: &[ParsedSegment],
        version: u16,
        order: u16,
        hktan: u16,
        allow_cancellation: bool,
        job: Option<&str>,
    ) -> Result<Self, AuthError> {
        let mut codes = Codes::default();
        let mut warning_summary = false;
        let mut conflicting = false;
        let mut status_advice = false;
        for s in segments {
            let bound = s.reference().is_some_and(|r| r == order || r == hktan);
            let entries = feedback(s)?;
            // Some banks attach repeated, undocumented 3982 notices to the
            // 3045 status instruction. Only that same HIRMS can qualify.
            let inquiry =
                job == Some("HKIPZ") && bound && entries.iter().any(|e| e.message.code() == "3045");
            for entry in entries {
                if inquiry && entry.message.code() == "3982" {
                    status_advice = true;
                    continue;
                }
                let n = code(&entry)?;
                if matches!(n, 30 | 3076 | 3955 | 3956)
                    && (s.reference().is_some() || n == 30)
                    && !bound
                {
                    return Err(AuthError::Unexpected("unrelated authorization feedback"));
                }
                // PIN/TAN D: only an order-scoped warning, never the global
                // summary or code 0030 alone, can permit a cancellation.
                match (n, s.reference()) {
                    (3020 | 3030, Some(r)) if allow_cancellation && r == order => {
                        codes.corrections.push(entry);
                        continue;
                    }
                    (10 | 3060, None) => (),
                    (30, Some(r)) if r == order && !codes.required => (),
                    _ => conflicting = true,
                }
                match n {
                    10 | 20 if bound => codes.positive = true,
                    30 => codes.required = true,
                    1050 if s.reference() == Some(4) => codes.upd_replaced = true,
                    3020 if s.reference() == Some(4) => codes.parameter_correction = true,
                    3060 if s.reference().is_none() => warning_summary = true,
                    3076 => codes.exempt = true,
                    3955 => codes.decoupled = true,
                    3956 => codes.pending = true,
                    90 | 900 | 3913 => codes.consumed = true,
                    3920 => (),
                    3040 => codes.paginated = true,
                    3045 | 3046 if job == Some("HKIPZ") && bound && !codes.instant_follow_up => {
                        codes.instant_follow_up = true;
                    }
                    3000..=3999 => return Err(AuthError::Feedback(n)),
                    _ => (),
                }
            }
        }
        if !codes.corrections.is_empty() {
            if conflicting || !codes.required {
                return Err(AuthError::Unexpected("ambiguous cancellation challenge"));
            }
        } else if warning_summary
            && !(codes.exempt || codes.decoupled || codes.pending || codes.instant_follow_up)
        {
            return Err(AuthError::Feedback(3060));
        }
        let (process, details) = Self::hitan(segments, version, hktan)?;
        if status_advice && process != Process::Status {
            return Err(AuthError::Feedback(3982));
        }
        Ok(Self {
            process,
            details,
            codes,
        })
    }
}
