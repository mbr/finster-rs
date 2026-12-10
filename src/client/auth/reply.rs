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
    /// Rejects missing, duplicate, stray or version-changing HITANs.
    pub fn inspect(
        segments: &[ParsedSegment],
        version: u16,
        order: u16,
        hktan: u16,
    ) -> Result<Self, AuthError> {
        let mut codes = Codes::default();
        let mut hitan = None;
        let mut warning_summary = false;
        for s in segments {
            if s.seg_type() == "HITAN" {
                if hitan.is_some() || s.reference() != Some(hktan) || s.version() != version {
                    return Err(AuthError::Unexpected(
                        "ambiguous HITAN version or segment reference",
                    ));
                }
                hitan = Some(
                    match version {
                        6 => s.decode_as::<Hitan6>().map(|r| (r.process, r.details)),
                        _ => s.decode_as::<Hitan7>().map(|r| (r.process, r.details)),
                    }
                    .map_err(AuthError::Decode)?,
                );
            }
            for entry in feedback(s)? {
                let n = code(&entry)?;
                let bound = s.reference().is_some_and(|r| r == order || r == hktan);
                if matches!(n, 30 | 3076 | 3955 | 3956)
                    && (s.reference().is_some() || n == 30)
                    && !bound
                {
                    return Err(AuthError::Unexpected("unrelated authorization feedback"));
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
                    3000..=3999 => return Err(AuthError::Feedback(n)),
                    _ => (),
                }
            }
        }
        // A summary can accompany an exemption or an app approval workflow.
        // It never authorizes a continuation or masks an individual warning.
        if warning_summary && !(codes.exempt || codes.decoupled || codes.pending) {
            return Err(AuthError::Feedback(3060));
        }
        let (process, details) = hitan.ok_or(AuthError::Unexpected("missing HITAN"))?;
        Ok(Self {
            process,
            details,
            codes,
        })
    }
}
