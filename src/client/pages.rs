//! Continuation points from order-referenced feedback.

use std::collections::HashSet;

use super::Error;
use crate::dialog::request::ResponseSegments;

/// Returns the next opaque point, not a judgment about job completion.
///
/// The limit counts continuations, so a terminal response at the limit is valid.
/// Rejecting previously followed points is a client safeguard against cycles.
pub(super) fn next(
    response: &ResponseSegments,
    seen: &mut HashSet<String>,
    limit: usize,
) -> Result<Option<String>, Error> {
    if response.has_error() {
        return Err(Error::Protocol("failed paginated response"));
    }
    let mut hints = response.codes.iter().filter(|c| c.message.code() == "3040");
    let Some(hint) = hints.next() else {
        return Ok(None);
    };
    let [token] = hint.parameters.as_slice() else {
        return Err(Error::Protocol("expected one continuation parameter"));
    };
    if hints.next().is_some() || token.is_empty() || token.chars().count() > 35 {
        return Err(Error::Protocol("invalid continuation point"));
    }
    if seen.len() >= limit || !seen.insert(token.clone()) {
        return Err(Error::Protocol("repeated or excessive continuation"));
    }
    Ok(Some(token.clone()))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::next;
    use crate::dialog::request::{ResponseCode, ResponseSegments};

    /// Constructs a correlated response with one feedback entry per parameter list.
    fn page(hints: &[&[&str]]) -> ResponseSegments {
        let mut reply = ResponseSegments::new();
        for parameters in hints {
            let mut hint = ResponseCode::new("3040".into(), String::new());
            hint.parameters
                .extend(parameters.iter().copied().map(String::from));
            reply.codes.push(hint);
        }
        reply
    }

    #[test]
    fn only_unambiguous_progress_consumes_the_continuation_budget() {
        let mut seen = HashSet::new();
        let long = "x".repeat(36);
        for malformed in [
            page(&[&[]]),
            page(&[&[""]]),
            page(&[&[&long]]),
            page(&[&["a", "b"]]),
            page(&[&["a"], &["b"]]),
        ] {
            assert!(next(&malformed, &mut seen, 3).is_err());
        }
        for code in ["3001", "9000"] {
            let mut failed = page(&[&["ignored"]]);
            failed
                .codes
                .push(ResponseCode::new(code.into(), String::new()));
            assert!(next(&failed, &mut seen, 3).is_err());
        }
        let opaque = format!("?:+{}", "\u{e4}".repeat(32));
        for point in [opaque.as_str(), "b"] {
            assert_eq!(
                next(&page(&[&[point]]), &mut seen, 3)
                    .expect("new point")
                    .as_deref(),
                Some(point)
            );
        }
        assert!(next(&page(&[&[&opaque]]), &mut seen, 3).is_err());
        next(&page(&[&["c"]]), &mut seen, 3).expect("last allowed point");
        assert!(next(&page(&[&["d"]]), &mut seen, 3).is_err());
        assert!(
            next(&page(&[]), &mut seen, 3)
                .expect("terminal page")
                .is_none()
        );
    }
}
