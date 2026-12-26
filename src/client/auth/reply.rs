//! Correlates authorization feedback and the HITAN payload without depending on wire order.

use super::{AuthError, init::LoginStatus};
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
    /// A job-specific result for the business parser, not proof of execution.
    pub terminal: Option<u16>,
    /// A processing reference accompanied by a disposition in the same `HIRMS`.
    pub processing: bool,
    /// A correction was reported at the potential HKVVB reference, not an ack.
    pub parameter_correction: bool,
    /// A user parameter replacement was announced on that same reference.
    pub upd_replaced: bool,
    /// The bank acknowledged the order or the HKTAN at segment scope.
    pub positive: bool,
    /// A valid status approval corroborated by a personalized login result.
    pub login_approved: bool,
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

/// Identifies the inquiries whose handlers validate empty and partial pages.
fn retrieval(job: &str) -> bool {
    [
        "HKCAZ", "HKCAN", "HKKAZ", "HKKAN", "HKVMK", "HKECA", "HKEKA", "HKEKP", "HKKAU", "HKKIF",
        "HKSPA", "HKCDB", "HKCDA", "HKCSB", "HKCMB", "HKCVB", "HKCUB", "HKCTD", "HKSSR", "HKBAZ",
        "HKDBS", "HKBBS", "HKDDB", "HKDDA", "HKDMB", "HKBMB", "HKDSB",
    ]
    .contains(&job)
}

/// Rejects partial results even when a payment also carries a success code.
fn payment_mutation(job: &str) -> bool {
    [
        "HKCCS", "HKCCM", "HKCSU", "HKCMU", "HKCUM", "HKIPZ", "HKIPM", "HKIPE", "HKCTA", "HKCSE",
        "HKCSA", "HKCSL", "HKCME", "HKCML", "HKCVE", "HKCVA", "HKCVL", "HKCDE", "HKCDU", "HKCDN",
        "HKCDL", "HKZDL", "HKZDF", "HKZDA", "HKDSE", "HKDSC", "HKBSE", "HKDSA", "HKBSA", "HKDSL",
        "HKBSL", "HKSCC", "HKDME", "HKDMC", "HKBME", "HKDML", "HKBML", "HKDSW", "HKDDE", "HKDDN",
        "HKDDU", "HKDDL", "HKAOM", "HKAUP", "HKAUB", "HKEUE",
    ]
    .contains(&job)
}

/// Restricts instant-payment follow-ups to the corresponding order or inquiry.
fn follow_up(job: &str, code: &str) -> bool {
    matches!(
        (job, code),
        ("HKIPZ" | "HKIPS", "3045")
            | ("HKIPZ" | "HKIPM" | "HKIPE", "3046")
            | ("HKIPM" | "HKIPE" | "HKISS", "3047")
            | ("HKIPE" | "HKISS", "3048")
    )
}

/// Distinguishes a payment processing reference from security failure `3070`.
fn processing_reference(job: &str, entries: &[FeedbackEntry]) -> bool {
    if !matches!(
        job,
        "HKCCS"
            | "HKCSU"
            | "HKCUM"
            | "HKIPZ"
            | "HKIPM"
            | "HKIPE"
            | "HKIPS"
            | "HKISS"
            | "HKDSE"
            | "HKDSC"
            | "HKDMC"
    ) {
        return false;
    }
    let mut references = entries.iter().filter(|e| e.message.code() == "3070");
    let Some(entry) = references.next() else {
        return false;
    };
    references.next().is_none()
        && entry.element.is_none()
        && matches!(entry.parameters.as_slice(), [id] if !id.is_empty())
        && entries.iter().any(|entry| {
            let code = entry.message.code();
            matches!(code, "0010" | "0020") || follow_up(job, code)
        })
}

/// Validates an order-level result before deferring to the job's data parser.
fn terminal(job: &str, entry: &FeedbackEntry) -> bool {
    if entry.message.code() == "3030" {
        return matches!(
            job,
            "HKCSE" | "HKCME" | "HKCDE" | "HKDSE" | "HKDSC" | "HKBSE" | "HKDME" | "HKDMC" | "HKBME"
        ) && matches!(entry.parameters.as_slice(), [value] if !value.is_empty());
    }
    if entry.element.is_some() {
        return false;
    }
    match entry.message.code() {
        "3010" => retrieval(job) || matches!(job, "HKIPS" | "HKISS"),
        "3040" => {
            !payment_mutation(job)
                && !matches!(job, "HKIPS" | "HKISS")
                && matches!(entry.parameters.as_slice(), [cursor] if !cursor.is_empty())
        }
        code => follow_up(job, code),
    }
}

/// Checks that a message without `HKTAN` did not initiate or defer authorization.
pub(super) fn check_unchallenged(segments: &[ParsedSegment]) -> Result<(), AuthError> {
    check_without_tan(segments, None)
}

/// Permits business advice only on the sole submitted order, never at login.
pub(super) fn check_without_tan(
    segments: &[ParsedSegment],
    job: Option<(&str, u16)>,
) -> Result<(), AuthError> {
    for s in segments {
        if s.seg_type() == "HITAN" {
            return Err(AuthError::Unexpected("unsolicited HITAN"));
        }
        let entries = feedback(s)?;
        let order = job.filter(|(_, n)| s.reference() == Some(*n));
        let processing = order.is_some_and(|(job, _)| processing_reference(job, &entries));
        let mut instruction = false;
        for entry in &entries {
            if processing && entry.message.code() == "3070" {
                continue;
            }
            let n = code(entry)?;
            if matches!(n, 30 | 90 | 900 | 3020 | 3076 | 3913 | 3955 | 3956) {
                return Err(AuthError::Feedback(n));
            }
            let Some((job, _)) = job else { continue };
            if n == 3920 || (n == 3060 && order.is_some() && payment_mutation(job)) {
                return Err(AuthError::Feedback(n));
            }
            let page = matches!(n, 3010 | 3040)
                && (retrieval(job) || payment_mutation(job) || matches!(job, "HKIPS" | "HKISS"));
            let correction = n == 3030 && matches!(job, "HKCSE" | "HKCME" | "HKCDE");
            if page || correction || matches!(n, 3045..=3048) {
                if instruction || order.is_none() || !terminal(job, entry) {
                    return Err(AuthError::Feedback(n));
                }
                instruction = true;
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
    ) -> Result<(), AuthError> {
        let (process, details) = Self::hitan(segments, flow.version, hktan)?;
        if process != Process::Submit
            || details.order_reference != flow.reference
            || details.medium.is_some() && details.medium != flow.medium
            || !flow.terminal_echo(&details)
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
        login: Option<LoginStatus>,
    ) -> Result<Self, AuthError> {
        let (process, details) = Self::hitan(segments, version, hktan)?;
        let parameters = login.as_ref().map_or(4, |status| status.parameters);
        let mut codes = Codes::default();
        let mut warning_summary = false;
        let mut parameter_warning = false;
        let mut conflicting = false;
        let mut status_advice = false;
        for s in segments {
            let bound = s.reference().is_some_and(|r| r == order || r == hktan);
            let entries = feedback(s)?;
            // A standalone continuation can carry the original payment result.
            // Process 4 never makes the appended HKTAN an order reference.
            let business = job.filter(|job| {
                s.reference() == Some(order)
                    || (bound && process != Process::Start && matches!(*job, "HKCCS" | "HKIPZ"))
            });
            let processing = business.is_some_and(|job| processing_reference(job, &entries));
            let cancellable = allow_cancellation
                && s.reference() == Some(order)
                && entries.iter().any(|e| e.message.code() == "0030");
            // Some banks attach repeated, undocumented 3982 notices to the
            // 3045 status instruction. Only that same HIRMS can qualify.
            let inquiry =
                business == Some("HKIPZ") && entries.iter().any(|e| e.message.code() == "3045");
            for entry in entries {
                if processing && entry.message.code() == "3070" && !codes.processing {
                    codes.processing = true;
                    continue;
                }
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
                    (3020 | 3030, _) if cancellable => {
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
                    // Formals C.3.1.3: replacement BPD or UPD must accompany
                    // the warning on the same reference.
                    3050 if job.is_none()
                        && s.reference() == Some(parameters)
                        && (login.is_none()
                            || entry.element.is_none() && entry.parameters.is_empty())
                        && segments.iter().any(|seg| {
                            seg.reference() == Some(parameters)
                                && matches!(seg.seg_type(), "HIBPA" | "HIUPA")
                        }) =>
                    {
                        parameter_warning = true
                    }
                    3060 if s.reference().is_none() => warning_summary = true,
                    3076 => codes.exempt = true,
                    3955 => codes.decoupled = true,
                    3956 => codes.pending = true,
                    90 | 900 | 3913 => {
                        if let Some(status) = &login {
                            if codes.consumed || s.reference() != Some(hktan) {
                                return Err(AuthError::Unexpected("ambiguous status approval"));
                            }
                            codes.login_approved = n == 900
                                && status.acknowledged
                                && entry.element.is_none()
                                && entry.parameters.is_empty();
                        }
                        codes.consumed = true;
                    }
                    3920 if login.is_some()
                        && s.reference() == Some(parameters)
                        && entry.element.is_none() =>
                    {
                        parameter_warning = true
                    }
                    3920 if job.is_none() && login.is_none() => (),
                    3010 | 3030 | 3040 | 3045..=3048
                        if codes.terminal.is_none()
                            && business.is_some_and(|job| terminal(job, &entry)) =>
                    {
                        codes.terminal = Some(n)
                    }
                    3000..=3999 => return Err(AuthError::Feedback(n)),
                    _ => (),
                }
            }
        }
        // Only a retrieval with its own page validator may finish on a
        // continuation alone. Other jobs still need independent feedback.
        if codes.terminal == Some(3040)
            && !(codes.exempt || job.is_some_and(retrieval) || codes.positive && !warning_summary)
        {
            return Err(AuthError::Feedback(3040));
        }
        if !codes.corrections.is_empty() {
            if conflicting || !codes.required {
                return Err(AuthError::Unexpected("ambiguous cancellation challenge"));
            }
        } else if warning_summary
            && !(parameter_warning
                || codes.exempt
                || codes.decoupled
                || codes.pending
                || codes.terminal.is_some()
                || codes.processing)
        {
            return Err(AuthError::Feedback(3060));
        }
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
