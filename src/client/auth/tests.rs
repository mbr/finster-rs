//! Multi-message authorization fixtures with independent wire headers and feedback groups.

use std::time::Duration;

use sec::Secret;

use super::{AuthError, AuthFlow, AuthOutcome, Pending, check_unchallenged};
use crate::{dialog::MessageBuilder, parse_message, segments::hi::Hitans7, wire::ParsedSegment};

/// One process-2 numeric input method.
const TAN: &str = "HITANS:3:7:2+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N:1'";
/// One process-2 method allowing two automatic status queries.
const APP: &str = "HITANS:3:7:2+1+1+0+N:N:0:901:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:15:3::J'";
/// A valid challenge deliberately precedes its controlling feedback.
const START: &str = "HITAN:6:7:4+4++r?+1+Check amount'HIRMS:7:2:3+0030::Authorization required'";

/// Parses a synthetic bank message body.
fn body(wire: &str) -> Vec<ParsedSegment> {
    parse_message(wire.as_bytes()).expect("valid fixture")
}

/// Starts with a decoded BPD method, not hand-constructed state.
fn flow(method: &str) -> AuthFlow {
    AuthFlow::new(
        7,
        &body(method)[0]
            .decode_as::<Hitans7>()
            .expect("method parameters")
            .methods[0],
        None,
    )
    .expect("supported method")
}

/// Extracts the pending branch of a bank reply.
fn pending(flow: AuthFlow, wire: &str, hktan: u16) -> Pending {
    match flow
        .receive(&body(wire), 3, hktan)
        .expect("valid pending response")
    {
        AuthOutcome::Challenge(p) => p,
        _ => panic!("premature completion"),
    }
}

/// Without a BPD count the bank selects the device in the initial challenge.
#[test]
fn bank_must_identify_the_medium_when_the_count_is_absent() {
    let method = TAN.replace(":N:1'", ":N'");
    assert!(matches!(
        flow(&method).receive(&body(START), 3, 4),
        Err(AuthError::Unexpected("missing bank-selected TAN medium"))
    ));
    let wire = START.replace("Check amount'", "Check amount+++Reader B'");
    let selected = pending(flow(&method), &wire, 4);
    assert_eq!(
        selected.flow.medium.expect("bank designation").reveal(),
        "Reader B"
    );
}

/// A challenge cannot switch the selected device before asking for a TAN.
#[test]
fn challenge_must_not_redirect_to_another_device() {
    let mut selected = flow(TAN);
    selected.medium = Some(Secret::new("Reader A".into()));
    let wire = START.replace("Check amount'", "Check amount+++Reader B'");
    assert!(matches!(
        selected.receive(&body(&wire), 3, 4),
        Err(AuthError::Unexpected("changed TAN medium"))
    ));
}

/// Continuations echo the opaque reference; unrelated feedback cannot authorize the order.
#[test]
fn interactive_requires_matching_code_reference_and_terminal_ack() {
    let next = || {
        pending(flow(TAN), START, 4)
            .resume(
                &mut MessageBuilder::new(),
                Some(Secret::new("012345".into())),
            )
            .expect("TAN continuation")
            .0
    };
    assert!(matches!(
        next().receive(
            &body("HIRMS:5:2:3+0020::Executed'HITAN:6:7:3+2++r?+1'"),
            3,
            3
        ),
        Ok(AuthOutcome::Complete)
    ));
    let echo = "HIRMS:5:2:3+0020::Executed'HITAN:6:7:3+2++r?+1+Check amount'";
    assert!(matches!(
        next().receive_job(&body(echo), 3, 3, Some("HKCCS")),
        Ok(AuthOutcome::Complete)
    ));
    for wrong in [
        "HIRMS:5:2:3+0020::Executed'HITAN:6:7:3+2++r?+1+Changed amount'",
        "HIRMS:5:2:3+0900::Valid'HITAN:6:7:3+2++r?+1+Check amount'",
        "HIRMS:5:2:3+0020::Executed'HITAN:6:7:3+2++other'",
        "HIRMS:5:2:3+0020::Executed'HITAN:6:7:3+2++r?+1++@3@img'",
        "HITAN:6:7:3+2++r?+1'HIRMS:7:2:3+0030::Authorization required'",
        "HITAN:6:7:3+2++r?+1'HIRMS:7:2:8+0020::Elsewhere'",
    ] {
        assert!(next().receive(&body(wrong), 3, 3).is_err());
    }
    for wire in [
        START.replace("HIRMS:7:2:3", "HIRMS:7:2:8"),
        START.replace("HITAN:6:7:4", "HITAN:6:7:3"),
        format!("{START}HITAN:8:7:4+4++another+Check again'"),
        format!("{START}HIRMG:8:2+9800::Abort'"),
        format!("{START}HIRMS:8:2:3+3030::Bank changed order'"),
        START.replace("0030", "0010"),
        format!("{START}HIRMG:8:2+3076::Exempt'"),
    ] {
        assert!(flow(TAN).receive(&body(&wire), 3, 4).is_err());
    }
    assert!(matches!(
        pending(flow(TAN), START, 4)
            .resume(&mut MessageBuilder::new(), Some(Secret::new("12x".into()))),
        Err(AuthError::InvalidTan)
    ));
}

/// An SCA exception is an explicit bank decision, not an empty or missing challenge.
#[test]
fn exemption_needs_code_and_fillers() {
    let wire = "HIRMG:5:2+3060::Warnings+3076::Exempt'HITAN:6:7:4+4++noref+nochallenge'";
    assert!(matches!(
        flow(TAN).receive(&body(wire), 3, 4),
        Ok(AuthOutcome::Complete)
    ));
    assert!(
        flow(TAN)
            .receive(&body(&wire.replace("noref", "actual")), 3, 4)
            .is_err()
    );
    assert!(
        flow(TAN)
            .receive(&body(&wire.replace("3076", "0010")), 3, 4)
            .is_err()
    );
    assert!(check_unchallenged(&body("HIRMS:7:2:3+0010::OK+0030::Authorize'")).is_err());
    assert!(check_unchallenged(&body("HIRMG:5:2+3956::Pending'")).is_err());
    assert!(check_unchallenged(&body("HIRMG:5:2+3957::Push'")).is_err());
}

/// An HKVVB update is not a warning about the identification or a payment.
#[test]
fn accepts_parameter_refresh_only_for_settings_with_replacement_data() {
    let wire = concat!(
        "HIRMG:2:2+0010::OK+3076::Exempt'HIRMS:3:2:4+3050::Parameters follow'",
        "HITAN:4:7:5+4++noref+nochallenge'HIUPA:5:4:4+user+4+0'"
    );
    assert!(matches!(
        flow(TAN).receive_login(&body(wire), 5, None),
        Ok(AuthOutcome::Complete)
    ));
    for wrong in [
        wire.replace("3:2:4", "3:2:3"),
        wire.replace("HIUPA", "HIUPD"),
    ] {
        assert!(flow(TAN).receive_login(&body(&wrong), 5, None).is_err());
    }
    assert!(
        flow(TAN)
            .receive_job(&body(wire), 4, 5, Some("HKCCS"))
            .is_err()
    );
}

/// A correction is not authorization and cannot initiate a TAN continuation.
#[test]
fn correction_is_limited_to_exempt_login_with_replaced_upd() {
    let wire = concat!(
        "HIRMG:2:2+3076::Exempt'HIRMS:3:2:3+0020::OK'",
        "HIRMS:4:2:4+1050::New UPD+3020::Corrected'",
        "HITAN:5:7:5+4++noref+nochallenge'HIUPA:6:4:4+user+4+0'"
    );
    assert!(matches!(
        flow(TAN).receive(&body(wire), 3, 5),
        Err(AuthError::Feedback(3020))
    ));
    assert!(check_unchallenged(&body("HIRMS:4:2:3+3020::Corrected'")).is_err());
    for wrong in [
        wire.replace("4:2:4", "4:2:3"),
        wire.replace("0020", "0940"),
        wire.replace("1050", "0940"),
        wire.replace("HIUPA", "HIUPD"),
        wire.replace("3076::Exempt", "0010::OK")
            .replace("0020::OK", "0020::OK+0030::Approve")
            .replace("noref+nochallenge", "ref+Approve"),
        wire.replace("noref+nochallenge", "ref+Approve"),
    ] {
        assert!(flow(TAN).receive_login(&body(&wrong), 5, None).is_err());
    }
}

/// Only explicit permission allows automated status checks.
#[test]
fn missing_automation_flag_requires_manual_confirmation() {
    for suffix in ["3'", "3:J:N'", "3:N:N'"] {
        let method = APP.replace("3::J'", suffix);
        let first = pending(
            flow(&method),
            "HIRMG:5:2+3955::Approve'HITAN:6:7:4+4++r1+Check app'",
            4,
        );
        assert_eq!(first.delay(), Duration::from_secs(15));
        assert!(first.manual());
    }
}

/// Returns the status-query state following an app challenge.
fn status() -> AuthFlow {
    pending(
        flow(APP),
        "HIRMG:2:2+3955::Approve'HITAN:3:7:4+4++ref+Original'",
        4,
    )
    .resume(&mut MessageBuilder::new(), None)
    .expect("status request")
    .0
}

/// Intermediate instructions do not replace the challenge bound to the order.
#[test]
fn terminal_echo_is_bound_across_pending_status() {
    let next = || {
        pending(
            status(),
            "HIRMG:2:2+3956::Pending'HITAN:3:7:3+S++ref+Waiting'",
            3,
        )
        .resume(&mut MessageBuilder::new(), None)
        .expect("last poll")
        .0
    };
    let reply = "HIRMS:2:2:3+0020::Executed'HITAN:3:7:3+S++ref+Original'";
    assert!(matches!(
        next().receive(&body(reply), 3, 3),
        Ok(AuthOutcome::Complete)
    ));
    for wrong in [
        reply.replace("Original", "Waiting"),
        reply.replace("ref", "other"),
        reply.replace("0020", "0900"),
        reply.replace("+S+", "+2+"),
    ] {
        assert!(next().receive(&body(&wrong), 3, 3).is_err());
    }
}

/// Only the corresponding job may interpret an empty page or a status instruction.
#[test]
fn job_instructions_are_terminal_only_for_their_own_order() {
    for (job, code) in [
        ("HKCAZ", "3010"),
        ("HKCAN", "3010"),
        ("HKCDB", "3010"),
        ("HKIPS", "3045"),
        ("HKIPS", "3010"),
        ("HKIPM", "3047"),
        ("HKIPE", "3047"),
        ("HKIPE", "3048"),
        ("HKISS", "3047"),
        ("HKISS", "3048"),
        ("HKISS", "3010"),
        ("HKIPZ", "0020::Executed+3070"),
        ("HKCSE", "0020::Executed+3030"),
        ("HKCME", "0020::Executed+3030"),
        ("HKCDE", "0020::Executed+3030"),
        ("HKDSE", "0010::Received+3070"),
        ("HKDSC", "0020::Executed+3070"),
        ("HKDMC", "0010::Received+3070"),
    ] {
        let feedback = format!("HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+{code}::Advice:opaque'");
        let exempt =
            format!("{feedback}HIRMS:4:2:4+3076::Exempt'HITAN:5:7:4+4++noref+nochallenge'");
        let final_reply = format!("{feedback}HITAN:4:7:3+S++ref'");
        assert!(
            matches!(
                flow(APP).receive_job(&body(&exempt), 3, 4, Some(job)),
                Ok(AuthOutcome::Complete)
            ),
            "{job} {code}"
        );
        assert!(
            matches!(
                status().receive_job(&body(&final_reply), 3, 3, Some(job)),
                Ok(AuthOutcome::Complete)
            ),
            "{job} {code}"
        );
        let challenge = format!("{feedback}HIRMS:4:2:4+3955::Approve'HITAN:5:7:4+4++ref+Original'");
        assert!(
            flow(APP)
                .receive_job(&body(&challenge), 3, 4, Some(job))
                .is_err()
        );
        let pending = final_reply.replace("3060", "3956");
        assert!(
            status()
                .receive_job(&body(&pending), 3, 3, Some(job))
                .is_err()
        );
    }
    for (job, codes) in [
        ("HKCCS", "3010::Empty"),
        ("HKCCS", "0020::Executed+3030::Changed:opaque"),
        ("HKCSE", "0020::Executed+3030::Changed"),
        ("HKCCS", "3070::Advice:id"),
        ("HKCCS", "0010::Received+3070::No reference"),
        ("HKCCS", "0020::Executed+3070::Ref:a+3070::Ref:b"),
        ("HKCCM", "0020::Executed+3040::More:cursor"),
        ("HKCAN", "3040::Missing cursor"),
        ("HKIPZ", "3047::Batch"),
        ("HKIPM", "3048::Scheduled"),
        ("HKISS", "3047::Retry+3048::Later"),
        ("HKCAN", "3010::Empty+3040::More:a"),
        ("HKCAN", "3040::More:a+3040::More:b"),
        ("HKCAZ", "0020::Done+3070::Advice:id"),
        ("HKCCS", "0020::Done"),
    ] {
        let wire = format!("HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+{codes}'HITAN:4:7:3+S++ref'");
        assert!(
            status().receive_job(&body(&wire), 3, 3, Some(job)).is_err(),
            "{job} {codes}"
        );
    }
}

/// An initial `HKTAN` never owns the business result, even if SCA was waived.
#[test]
fn misplaced_advice_cannot_disappear_on_exemption() {
    for (job, warning) in [
        ("HKCAZ", "3040::More:cursor"),
        ("HKCAN", "3010::Empty"),
        ("HKIPS", "3045::Retry"),
        ("HKCCS", "3070::Reference:id"),
    ] {
        let wire = format!(
            "HIRMG:2:2+3076::Exempt'HIRMS:3:2:3+0020::Done'HIRMS:4:2:4+0020::OK+{warning}'HITAN:5:7:4+4++noref+nochallenge'"
        );
        assert!(
            flow(APP)
                .receive_job(&body(&wire), 3, 4, Some(job))
                .is_err()
        );
    }
}

/// Sparda-Bank Suedwest permits 150 polls and DKB permits 999. Zero is unlimited.
#[test]
fn decoupled_status_honors_the_advertised_query_count() {
    let start = "HIRMS:2:2:4+3955::Approve in app'HITAN:3:7:4+4++ref+Approve'";
    let wait = body("HIRMS:2:2:3+3956::Pending'HITAN:3:7:3+S++ref'");
    for (limit, first, retry) in [(150, 2, 2), (999, 5, 3), (0, 1, 1)] {
        let method = APP.replace(":2:15:3::J", &format!(":{limit}:{first}:{retry}::J"));
        let mut next = pending(flow(&method), start, 4);
        for query in 1..=if limit == 0 { 1000 } else { limit } {
            let delay = if query == 1 { first } else { retry };
            assert_eq!(next.delay(), Duration::from_secs(delay));
            let (flow, n, _) = next.resume(&mut MessageBuilder::new(), None).expect("poll");
            let result = flow.receive(&wait, 3, n);
            if query == limit {
                assert!(matches!(result, Err(AuthError::PollLimit)));
                break;
            }
            let AuthOutcome::Challenge(pending) = result.expect("more polls allowed") else {
                panic!("pending status cannot complete approval");
            };
            next = pending;
        }
    }
}

/// Pending status cannot override query limits, change the reference or trigger a TAN prompt.
#[test]
fn decoupled_status_is_bounded_and_never_resubmits() {
    let start =
        "HIRMG:5:2+3060::Warnings'HIRMS:6:2:4+3955::Approve in app'HITAN:7:7:4+4++r1+Check app'";
    let wait = "HITAN:8:7:3+S++r1+nochallenge'HIRMG:9:2+3060::Warnings+3956::Pending'";
    let first = || pending(flow(APP), start, 4);
    let step = |p: Pending| {
        let (flow, n, tan) = p
            .resume(&mut MessageBuilder::new(), None)
            .expect("status continuation");
        assert_eq!(n, 3);
        assert!(tan.is_none());
        flow
    };
    assert!(first().decoupled());
    assert_eq!(first().delay(), Duration::from_secs(15));
    let second = pending(step(first()), wait, 3);
    assert_eq!(second.delay(), Duration::from_secs(3));
    assert!(second.details().challenge.is_none());
    assert!(matches!(
        step(second).receive(&body(wait), 3, 3),
        Err(AuthError::PollLimit)
    ));
    assert!(matches!(
        step(first()).receive(&body("HITAN:8:7:3+S++r1'HIRMS:9:2:3+0020::Done'"), 3, 3),
        Ok(AuthOutcome::Complete)
    ));
    for (job, feedback) in [
        ("HKIPZ", "HIRMG:9:2+3982::Notice'HIRMS:10:2:3+3045::Check'"),
        (
            "HKIPZ",
            "HIRMS:9:2:3+3045::Check+3982::Notice+3983::Unknown'",
        ),
        ("HKCCS", "HIRMS:9:2:3+3982::Notice+0020::Executed'"),
    ] {
        let reply = body(&format!("HITAN:8:7:3+S++r1'{feedback}"));
        assert!(step(first()).receive_job(&reply, 3, 3, Some(job)).is_err());
    }
    for wire in [
        format!("{start}HIRMG:7:2+3957::Wait for push'"),
        start.replace("3955", "0030"),
    ] {
        assert!(flow(APP).receive(&body(&wire), 3, 4).is_err());
    }
    assert!(
        step(first())
            .receive(&body(&wait.replace("r1", "r2")), 3, 3)
            .is_err()
    );
}
