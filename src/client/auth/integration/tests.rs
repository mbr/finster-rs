//! Exercises the business authorization boundary against a scripted bank.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use sec::Secret;

use super::Authorization;
use crate::{
    client::{
        Client, Error,
        auth::AuthError,
        capabilities::Capabilities,
        operation::{Operation, Step},
        statements::turnover::{TurnoverFormat, TurnoverReport},
    },
    dialog::{DialogConfig, request::ResponseSegments},
    parse_message,
    segments::hk::{Hkcan1, Hkccs1},
    transport::Transport,
};

/// Snapshot from a synthetic login advertising a numeric TAN method.
const PARAMETERS: &str = concat!(
    "HITANS:3:7:4+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N:1'",
    "HIRMS:4:2:4+3920::Allowed:900'",
    "HIPINS:5:1:4+1+1+0+:::::HKCCS:J'"
);

/// An unusable advertisement cannot authorize its function or obscure a
/// separately decodable, permitted method. Later replies cannot switch it.
#[test]
fn automatic_binding_needs_permission_and_supported_parameters() {
    let caps = |wire: &str| {
        Capabilities::from_init(&parse_message(wire.as_bytes()).expect("parameters"))
            .expect("capabilities")
    };
    let wire = PARAMETERS.replace("Allowed:900", "Allowed:920:900");
    let mut auth = Authorization::default();
    auth.after_sync(&caps(&format!("{wire}HITANS:6:6:4+1'")))
        .expect("permitted v7 binding");
    assert_eq!(auth.requested_function(), Some(900));
    assert!(matches!(
        auth.ingest(&caps("HIRMS:4:2:4+3920::Allowed:920'")),
        Err(AuthError::NoMethod)
    ));
    assert!(matches!(
        Authorization::default()
            .after_sync(&caps(&PARAMETERS.replace("Allowed:900", "Allowed:920"))),
        Err(AuthError::NoMethod)
    ));
}

/// Only a permitted app method with automatic polling outranks the bank's
/// first supported method for headless login. No challenge has been sent yet.
#[test]
fn headless_method_selection() {
    let app = "HITANS:6:7:4+1+1+1+N:N:0:921:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:2:N:N:00:2:N:9:2:15:3::J'";
    let second = app.replace(":6:7:", ":7:7:").replace(":921:", ":922:");
    for (allowed, automatic, expected, sole) in [
        ("900:921", true, 921, true),
        ("921:900", true, 921, true),
        ("900:921:922", true, 921, false),
        ("900:921", false, 900, false),
        ("900", true, 900, false),
    ] {
        let params = PARAMETERS.replace("Allowed:900", &format!("Allowed:{allowed}"));
        let wire = format!("{params}{app}{second}");
        let wire = if automatic {
            wire
        } else {
            wire.replace("::J'", "::N'")
        };
        let caps = Capabilities::from_init(&parse_message(wire.as_bytes()).expect("parameters"))
            .expect("capabilities");
        let mut auth = Authorization::headless();
        auth.after_sync(&caps).expect("permitted method");
        let method = auth.two_step.expect("two-step method");
        assert_eq!((method.function, method.sole_automatic), (expected, sole));
        let mut interactive = Authorization::default();
        interactive
            .after_sync(&caps)
            .expect("first permitted method");
        assert_eq!(interactive.function(), &allowed[..3]);
    }
}

/// DKB permits a reader scheme the client cannot use, even by explicit choice.
#[test]
fn unknown_scheme_is_never_bound() {
    let reader = "900:2:QR:Secoder_UC:1.0:Reader:6:1:Label:80:N:4:N:0:0:N:N:00:0:N";
    for (version, next) in [
        (6, "::901:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N"),
        (
            7,
            ":::::::901:2:APP:Decoupled::App:::Status:80:N:4:N:0:0:N:N:00:0:N::2:1:1::J",
        ),
    ] {
        let wire = format!(
            "HITANS:3:{version}:4+1+1+0+N:N:0:{reader}{next}'HIRMS:4:2:4+3920::Allowed:900:901'"
        );
        let caps = Capabilities::from_init(&parse_message(wire.as_bytes()).expect("parameters"))
            .expect("capabilities");
        for mut auth in [Authorization::default(), Authorization::headless()] {
            auth.after_sync(&caps).expect("supported alternative");
            assert_eq!(auth.requested_function(), Some(901));
        }
        let mut explicit = Authorization::two_step(900).expect("valid function");
        assert!(matches!(
            explicit.ingest(&caps),
            Err(AuthError::Unsupported(_))
        ));
        assert!(matches!(explicit.init_flow(), Err(AuthError::NoMethod)));
    }
}

/// The headless client must not ignore an explicit device preference.
#[test]
fn headless_does_not_discard_a_configured_device() {
    let caps = Capabilities::from_init(&parse_message(PARAMETERS.as_bytes()).expect("parameters"))
        .expect("capabilities");
    let mut auth = Authorization::headless().with_medium(Secret::new("Phone".into()));
    assert!(matches!(
        auth.after_sync(&caps),
        Err(AuthError::Unsupported(_))
    ));
    assert!(auth.requested_function().is_none());
}

/// An order correction requiring a TAN, with a bank-assigned reference.
const CORRECTION: &str = concat!(
    "HIRMG:2:2+0010::OK+3060::Warnings'",
    "HIRMS:3:2:3+0030::Authorization required+3030::Amount corrected'",
    "HITAN:4:7:4+4++bank?+1+Check amount'"
);

/// The cancellation acknowledgment refers to the standalone `HKTAN`.
const CANCELLED: &str = "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0031::Cancelled'HITAN:4:7:3+2++bank?+1'";

/// Counts messages and verifies that the TAN is only in the second trailer.
#[derive(Default)]
struct Peer {
    /// Number of submitted messages.
    sent: AtomicUsize,
    /// Whether approval happens on a separate device.
    decoupled: bool,
    /// Overrides the ordinary payment challenge.
    initial: Option<String>,
    /// When present, expect cancellation rather than approval.
    cancellation: Option<String>,
    /// Expected request segment types and reply for each scripted exchange.
    script: Vec<(&'static [&'static str], &'static str)>,
}

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        tokio::task::yield_now().await;
        let n = self.sent.fetch_add(1, Ordering::Relaxed) + 1;
        let outer = parse_message(wire).expect("message");
        let payload = outer[2].de(0, 0).expect("container");
        let signed = parse_message(payload).expect("signed payload");
        let [signature, jobs @ .., trailer] = signed.as_slice() else {
            panic!("malformed signed message")
        };
        assert_eq!(signature.de(1, 0), Some(&b"900"[..]));
        let body = match (n, jobs) {
            _ if !self.script.is_empty() => {
                let (expected, reply) = self.script[n - 1];
                assert!(
                    jobs.iter()
                        .map(|s| s.seg_type())
                        .eq(expected.iter().copied())
                );
                if jobs[0].seg_type() == "HKCAN" {
                    let order = jobs[0].decode_as::<Hkcan1>().expect("camt order");
                    assert_eq!(order.aufsetzpunkt.as_deref(), (n > 1).then_some("next:+"));
                } else if jobs[0].seg_type() == "HKTAN" {
                    assert_eq!(jobs[0].de(0, 0), Some(b"S".as_slice()));
                    assert_eq!(jobs[0].de(4, 0), Some(b"ref".as_slice()));
                }
                reply
            }
            (1, [transfer, hktan]) => {
                assert_eq!((transfer.seg_type(), transfer.seg_num()), ("HKCCS", 3));
                assert_eq!(
                    *hktan,
                    parse_message(b"HKTAN:4:7+4+HKCCS'").expect("start")[0]
                );
                assert_eq!(trailer.de(2, 1), None);
                if let Some(initial) = &self.initial {
                    initial.as_str()
                } else if self.decoupled {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3955::Approve in app'HITAN:4:7:4+4++ref+Check amount'"
                } else {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0030::Authorization required'HITAN:4:7:4+4++ref+Check amount'"
                }
            }
            (2 | 3, [hktan]) if self.decoupled => {
                assert_eq!(hktan.seg_type(), "HKTAN");
                assert_eq!(hktan.de(0, 0), Some(&b"S"[..]));
                assert_eq!(trailer.de(2, 1), None);
                if n == 2 {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3956::Pending'HITAN:4:7:3+S++ref+nochallenge'"
                } else {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+S++ref'"
                }
            }
            (2, [hktan]) => {
                if let Some(reply) = &self.cancellation {
                    let control =
                        std::str::from_utf8(signature.de(2, 0).expect("control reference"))
                            .expect("ASCII");
                    let expected =
                        format!("HKTAN:3:7+2++++bank?+1+N+J'HNSHA:4:2+{control}++test:654321'");
                    assert!(payload.ends_with(expected.as_bytes()));
                    reply.as_str()
                } else {
                    assert_eq!(hktan.seg_type(), "HKTAN");
                    assert_eq!(hktan.de(0, 0), Some(&b"2"[..]));
                    assert_eq!(trailer.de(2, 1), Some(&b"123456"[..]));
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+2++ref'"
                }
            }
            (3, [end]) if self.cancellation.is_some() => {
                assert_eq!(end.seg_type(), "HKEND");
                assert_eq!(trailer.de(2, 1), None);
                "HIRMG:2:2+0100::Closed'"
            }
            _ => panic!("unexpected order or replay"),
        };
        let end = parse_message(body.as_bytes()).expect("bank reply").len() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:2+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{end}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Advertises an interactive method or the supplied polling policy.
fn parameters(app: Option<&str>) -> String {
    if let Some(delays) = app {
        PARAMETERS.replace(
            "ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N:1'",
            &format!("APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:{delays}'"),
        )
    } else {
        PARAMETERS.to_owned()
    }
}

/// Opens a synthetic business dialog with either interactive or app approval.
fn ready(app: Option<&str>, timeout: Duration) -> Client<Peer> {
    let peer = Peer {
        decoupled: app.is_some(),
        ..Default::default()
    };
    configured(peer, &parameters(app), timeout)
}

/// Advertises cancellation for the selected method and scripts both replies.
fn cancellable() -> Client<Peer> {
    let peer = Peer {
        initial: Some(CORRECTION.into()),
        cancellation: Some(CANCELLED.into()),
        ..Default::default()
    };
    configured(
        peer,
        &PARAMETERS.replace(":4:N:0:0:", ":4:J:0:0:"),
        Duration::from_secs(5),
    )
}

/// Binds the scripted bank's advertised method to an active dialog.
fn configured(peer: Peer, parameters: &str, timeout: Duration) -> Client<Peer> {
    let mut client = Client::new(
        peer,
        DialogConfig {
            user_id: "12345".into(),
            bank_code: "10020030".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    client
        .set_authorization(
            Authorization::two_step(900)
                .expect("function")
                .with_poll_timeout(timeout),
        )
        .expect("new client");
    client.capabilities =
        Capabilities::from_init(&parse_message(parameters.as_bytes()).expect("parameters"))
            .expect("capabilities")
            .into();
    client
        .auth
        .ingest(&client.capabilities)
        .expect("permitted method");
    client.activate();
    client
}

/// Drives the same signed order through the shared business exchange.
fn payment(
    client: &mut Client<Peer>,
) -> Operation<impl Future<Output = Result<ResponseSegments, Error>>> {
    let request = parse_message(b"HKCCS:3:1+I:B+desc+@1@x'").expect("order")[0]
        .decode_as::<Hkccs1>()
        .expect("transfer");
    client
        .steps
        .clone()
        .run(client.authorized_exchange(request))
}

/// Only a valid TAN yields a receipt; abandoning the step disables the dialog.
#[tokio::test]
async fn payment_is_sent_once_and_only_terminal_business_feedback_is_returned() {
    for approve in [true, false] {
        let mut client = ready(None, Duration::from_secs(5));
        let Step::EnterTan(step) = payment(&mut client).start().await.expect("payment") else {
            panic!("expected a TAN challenge");
        };
        assert_eq!(
            step.details().challenge.as_ref().expect("text").reveal(),
            "Check amount"
        );
        if approve {
            let Step::Complete(receipt) = step
                .submit(Secret::new("123456".into()))
                .await
                .expect("approved")
            else {
                panic!("unexpected second challenge");
            };
            assert!(receipt.data.is_empty());
            assert_eq!(receipt.codes[0].message.code(), "0020");
            assert!(client.ensure_active().is_ok());
        } else {
            drop(step);
            assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
        }
        assert_eq!(
            client.transport.sent.load(Ordering::Relaxed),
            if approve { 2 } else { 1 }
        );
    }
}

/// Checks the next business operation fails before it reaches the transport.
async fn assert_poisoned(client: &mut Client<Peer>, sent: usize) {
    assert!(matches!(payment(client).await, Err(Error::Poisoned)));
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), sent);
}

/// The correction can only be cancelled, and confirmation frees the dialog.
#[tokio::test]
async fn corrected_payment_is_cancelled_once_with_the_bank_reference() {
    for code in ["3030", "3020"] {
        let mut client = cancellable();
        client.transport.initial = Some(CORRECTION.replace("3030", code));
        let Step::CancelWithTan(step) = payment(&mut client).start().await.expect("correction")
        else {
            panic!("expected cancellation for {code}");
        };
        assert_eq!(
            step.details().challenge.as_ref().expect("text").reveal(),
            "Check amount"
        );
        assert_eq!(
            step.details()
                .order_reference
                .as_ref()
                .expect("reference")
                .reveal(),
            "bank+1"
        );
        let [warning] = step.warnings() else {
            panic!("expected only the order correction");
        };
        assert_eq!(warning.message.code(), code);
        assert_eq!(warning.message.text(), Some("Amount corrected"));
        step.cancel(Secret::new("654321".into()))
            .await
            .expect("confirmed cancellation");
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 2);
        client.close().await.expect("reusable dialog");
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 3);
    }
}

/// Permission alone does not turn an ordinary challenge into cancellation.
#[tokio::test]
async fn ordinary_payment_still_requests_approval_when_cancellation_is_allowed() {
    let mut client = cancellable();
    client.transport.initial = None;
    let Step::EnterTan(step) = payment(&mut client).start().await.expect("payment") else {
        panic!("expected ordinary TAN approval");
    };
    drop(step);
    assert_poisoned(&mut client, 1).await;
}

/// The `HKCCS` and `HKTAN` references are both valid but not interchangeable.
#[tokio::test]
async fn cancellation_cannot_combine_feedback_from_different_segments() {
    for (order, tan) in [("0030", "3030"), ("0030", "3020"), ("3030", "0030")] {
        let mut client = cancellable();
        client.transport.initial = Some(format!(
            "HIRMG:2:2+0010::OK'HIRMS:3:2:3+{order}::Order'HIRMS:4:2:4+{tan}::TAN'HITAN:5:7:4+4++bank?+1+Check amount'"
        ));
        assert!(
            payment(&mut client).start().await.is_err(),
            "HKCCS {order}, HKTAN {tan}"
        );
        assert_poisoned(&mut client, 1).await;
    }
}

/// Both codes must belong to the order and match a permitted challenge.
#[tokio::test]
async fn cancellation_requires_permission_and_unambiguous_order_feedback() {
    let mut denied = ready(None, Duration::from_secs(5));
    denied.transport.initial = Some(CORRECTION.into());
    assert!(payment(&mut denied).start().await.is_err());
    assert_poisoned(&mut denied, 1).await;

    for initial in [
        CORRECTION.replace("+0030::Authorization required", ""),
        CORRECTION
            .replace("+3030::Amount corrected", "")
            .replace("0010::OK", "3030::Corrected"),
        CORRECTION
            .replace("0030::Authorization required+", "")
            .replace("0010::OK", "0030::Authorize"),
        CORRECTION.replace("0010::OK", "0020::Executed"),
        CORRECTION.replace("+3030::", "+0010::OK+3030::"),
        CORRECTION.replace("+3030::", "+3040::More+3030::"),
        CORRECTION.replace("HITAN:4:7:4", "HITAN:4:7:3"),
        CORRECTION.replace("+4++bank", "+2++bank"),
        CORRECTION.replace("bank?+1", "noref"),
        CORRECTION.replace("Check amount", "nochallenge"),
    ] {
        let mut client = cancellable();
        client.transport.initial = Some(initial.clone());
        assert!(payment(&mut client).start().await.is_err(), "{initial}");
        assert_poisoned(&mut client, 1).await;
    }
}

/// Neither generic success nor an uncorrelated cancellation releases the client.
#[tokio::test]
async fn cancellation_needs_a_matching_terminal_acknowledgment() {
    for reply in [
        CANCELLED.replace("0031", "0020"),
        "HIRMG:2:2+0031::Cancelled'HITAN:3:7:3+2++bank?+1'".into(),
        CANCELLED.replace("HIRMS:3:2:3", "HIRMS:3:2:4"),
        CANCELLED.replace("0031::Cancelled", "0031::Cancelled+0020::Executed"),
        CANCELLED.replace("0010::OK", "0010::OK+0030::Authorize"),
        CANCELLED.replace("HITAN:4:7:3+2++bank?+1'", ""),
        CANCELLED.replace("HITAN:4:7:3", "HITAN:4:7:4"),
        format!("{CANCELLED}HITAN:5:7:3+2++bank?+1'"),
        CANCELLED.replace("+2++bank?+1", "+4++bank?+1+Check again"),
        CANCELLED.replace("+2++bank?+1", "+2"),
        CANCELLED.replace("bank?+1", "other"),
        CANCELLED.replace("bank?+1", "bank?+1+Check again"),
    ] {
        let mut client = cancellable();
        client.transport.cancellation = Some(reply.clone());
        let Step::CancelWithTan(step) = payment(&mut client).start().await.expect("correction")
        else {
            panic!("expected cancellation");
        };
        assert!(
            step.cancel(Secret::new("654321".into())).await.is_err(),
            "{reply}"
        );
        assert_poisoned(&mut client, 2).await;
    }
}

/// A malformed TAN fails before the bank receives a cancellation request.
#[tokio::test]
async fn cancellation_validates_the_advertised_tan_format() {
    let mut client = cancellable();
    let Step::CancelWithTan(step) = payment(&mut client).start().await.expect("correction") else {
        panic!("expected cancellation");
    };
    assert!(matches!(
        step.cancel(Secret::new("12x".into())).await,
        Err(Error::Authorization(AuthError::InvalidTan))
    ));
    assert_poisoned(&mut client, 1).await;
}

/// Dropping the decision or its unpolled answer cannot send or unlock anything.
#[tokio::test]
async fn abandoning_cancellation_poisons_the_client_without_sending() {
    for answer in [false, true] {
        let mut client = cancellable();
        let Step::CancelWithTan(step) = payment(&mut client).start().await.expect("correction")
        else {
            panic!("expected cancellation");
        };
        if answer {
            drop(step.cancel(Secret::new("654321".into())));
        } else {
            drop(step);
        }
        assert_poisoned(&mut client, 1).await;
    }
}

/// A nested operation yields to the outer driver without restarting either call.
#[tokio::test]
async fn nested_challenge_preserves_the_outer_result() {
    let mut client = ready(None, Duration::from_secs(5));
    let previous = String::from("earlier page");
    let operation = client.steps.clone().run(async {
        let receipt = payment(&mut client).await?;
        Ok((previous, receipt.codes))
    });
    let Step::EnterTan(request) = operation.start().await.expect("nested challenge") else {
        panic!("expected a TAN challenge");
    };
    let Step::Complete((first, codes)) = request
        .submit(Secret::new("123456".into()))
        .await
        .expect("approval")
    else {
        panic!("unexpected further challenge");
    };
    assert_eq!(first, "earlier page");
    assert_eq!(codes[0].message.code(), "0020");
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 2);
}

/// Dropping an unpolled answer cannot authorize the order or free the dialog.
#[tokio::test]
async fn abandoning_a_status_check_sends_nothing() {
    let mut client = ready(Some("0:0::N"), Duration::from_secs(5));
    let Step::ConfirmOnDevice(step) = payment(&mut client).start().await.expect("order") else {
        panic!("expected app challenge");
    };
    assert!(step.manual());
    drop(step.poll());
    assert!(client.ensure_active().is_err());
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 1);
}

/// Each status check requires its own continuation, even on a textless retry.
#[tokio::test]
async fn status_is_polled_only_when_the_caller_advances() {
    for (params, manual) in [("0:0::J", false), ("0:0::N", true)] {
        let mut client = ready(Some(params), Duration::from_secs(5));
        let Step::ConfirmOnDevice(first) = payment(&mut client).start().await.expect("order")
        else {
            panic!("expected app challenge");
        };
        assert_eq!(first.manual(), manual);
        assert!(first.details().challenge.is_some());
        let Step::ConfirmOnDevice(second) = first.poll().await.expect("pending") else {
            panic!("expected another status check");
        };
        assert_eq!(second.manual(), manual);
        assert!(second.details().challenge.is_none());
        let Step::Complete(receipt) = second.poll().await.expect("confirmed") else {
            panic!("unexpected further poll");
        };
        assert_eq!(receipt.codes[0].message.code(), "0020");
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 3);
    }
}

/// Caller time satisfies the minimum wait on both the first and next query.
#[tokio::test]
async fn approval_wait_overlaps_each_poll_delay() {
    let mut client = ready(Some("1:1::N"), Duration::from_millis(2600));
    let Step::ConfirmOnDevice(first) = payment(&mut client).start().await.expect("order") else {
        panic!("expected app challenge");
    };
    let start = tokio::time::Instant::now();
    tokio::time::sleep(Duration::from_millis(650)).await;
    let Step::ConfirmOnDevice(next) = first.poll().await.expect("first poll") else {
        panic!("expected pending approval");
    };
    assert!(start.elapsed() >= Duration::from_millis(990));
    tokio::time::sleep(Duration::from_millis(1050)).await;
    assert!(matches!(next.poll().await, Ok(Step::Complete(_))));
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 3);
}

/// Scripts one payment sent without `HKTAN`.
fn unchallenged(reply: &'static str) -> Client<Peer> {
    configured(
        Peer {
            script: vec![(&["HKCCS"], reply)],
            ..Default::default()
        },
        &PARAMETERS.replace("HKCCS:J", "HKCCS:N"),
        Duration::from_secs(5),
    )
}

/// The same order advice must survive extraction with or without an exemption.
#[tokio::test]
async fn processing_reference_requires_its_own_payment_disposition() {
    let receipt = "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+0010::Received+3070::Processing:abc?:1'";
    for exempt in [true, false] {
        let mut client = if exempt {
            let mut client = ready(None, Duration::from_secs(5));
            client.transport.initial = Some(format!(
                "{receipt}HIRMS:4:2:4+3076::Exempt'HITAN:5:7:4+4++noref+nochallenge'"
            ));
            client
        } else {
            unchallenged(receipt)
        };
        let result = payment(&mut client).await.expect("payment receipt");
        assert_eq!(result.codes.len(), 2);
        assert_eq!(result.codes[1].message.code(), "3070");
        assert_eq!(result.codes[1].parameters, ["abc:1"]);
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 1);
    }
    for reply in [
        "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+0020::OK'",
        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3070::Processing:abc'",
        "HIRMG:2:2+3070::Processing:abc'HIRMS:3:2:3+0020::OK'",
        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK+3040::More:cursor'",
        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Received+0020::Executed'",
    ] {
        let mut client = unchallenged(reply);
        assert!(payment(&mut client).await.is_err());
        assert_poisoned(&mut client, 1).await;
    }
}

/// An exemption may return an empty result but cannot hide a continuation.
#[tokio::test]
async fn exempt_period_read_distinguishes_empty_from_misdirected_partial() {
    let params = parameters(Some("0:0::J")).replace("HKCCS:J", "HKCAZ:J")
        + concat!(
            "HICAZS:6:1:4+1+1+1+90:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08'",
            "HISPAS:7:3:4+1+1+1+N:J:N:N:0'HIUPA:8:4:4+12345+4+0'",
            "HIUPD:9:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKCAZ:1'"
        );
    for (empty, reply) in [
        (
            true,
            "HIRMG:2:2+3060::Warnings+3076::Exempt'HIRMS:3:2:3+3010::Empty'HITAN:4:7:4+4++noref+nochallenge'",
        ),
        (
            false,
            concat!(
                "HIRMG:2:2+3076::Exempt'HIRMS:3:2:3+0020::OK'HIRMS:4:2:4+3040::More:cursor'",
                "HITAN:5:7:4+4++noref+nochallenge'",
                "HICAZ:6:1:3+::1234567::280:10020030+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@1@x'"
            ),
        ),
    ] {
        let peer = Peer {
            script: vec![(&["HKCAZ", "HKTAN"], reply)],
            ..Default::default()
        };
        let mut client = configured(peer, &params, Duration::from_secs(5));
        let id = *client.accounts().next().expect("fixture account").0;
        let result = client
            .transactions(
                &id,
                None,
                None,
                TurnoverFormat::Camt052("urn:iso:std:iso:20022:tech:xsd:camt.052.001.08"),
            )
            .await;
        if empty {
            let pages = result.expect("empty result");
            assert_eq!(pages.len(), 1);
            assert!(pages[0].records.is_empty() && !pages[0].more);
        } else {
            assert!(matches!(result, Err(Error::Unconfirmed { .. })));
            assert_poisoned(&mut client, 1).await;
        }
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 1);
    }
}

/// A polled first page leads to one exempt continuation with the exact cursor.
#[tokio::test]
async fn approved_turnover_pages_reach_the_statement_validator() {
    let params = parameters(Some("0:0::J")).replace("HKCCS:J", "HKCAN:J")
        + concat!(
            "HICANS:6:7:4+1+1+1+90:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08'",
            "HIUPA:7:4:4+12345+4+0'HIUPD:8:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKCAN:1'"
        );
    let peer = Peer {
        script: vec![
            (
                &["HKCAN", "HKTAN"],
                "HIRMG:2:2+3955::Approve'HITAN:3:7:4+4++ref+Check app'",
            ),
            (
                &["HKTAN"],
                concat!(
                    "HIRMG:2:2+3060::Warnings'HIRMS:3:2:3+3040::More:next?:?+'HITAN:4:7:3+S++ref+Check app'",
                    "HICAN:5:1:3+::1234567::280:10020030+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@1@a'"
                ),
            ),
            (
                &["HKCAN", "HKTAN"],
                concat!(
                    "HIRMG:2:2+3076::Exempt'HIRMS:3:2:3+0020::OK'HITAN:4:7:4+4++noref+nochallenge'",
                    "HICAN:5:1:3+::1234567::280:10020030+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@1@b'"
                ),
            ),
        ],
        ..Default::default()
    };
    let mut client = configured(peer, &params, Duration::from_secs(5));
    let id = *client.accounts().next().expect("fixture account").0;
    let mut pages = Vec::new();
    let Step::ConfirmOnDevice(step) = client
        .new_transactions(
            &id,
            TurnoverFormat::Camt052("urn:iso:std:iso:20022:tech:xsd:camt.052.001.08"),
            |page| {
                let [TurnoverReport::Camt052(row)] = page.records.as_slice() else {
                    panic!("expected one camt field");
                };
                pages.push((row.booked[0][0], page.more));
                Ok(())
            },
        )
        .start()
        .await
        .expect("challenge")
    else {
        panic!("expected approval");
    };
    assert!(matches!(step.poll().await, Ok(Step::Complete(()))));
    assert_eq!(pages, [(b'a', true), (b'b', false)]);
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 3);
}

/// Both caller time and the bank's minimum delay count against the same budget.
#[tokio::test]
async fn expired_approvals_do_not_send_a_status_query() {
    for delay in [0, 15] {
        let mut client = ready(Some(&format!("{delay}:3::J")), Duration::from_millis(5));
        let Step::ConfirmOnDevice(step) = payment(&mut client).start().await.expect("order") else {
            panic!("expected app challenge");
        };
        assert_eq!(step.delay(), Duration::from_secs(delay));
        if delay == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(matches!(
            step.poll().await,
            Err(Error::Authorization(AuthError::PollTimeout))
        ));
        assert!(client.ensure_active().is_err());
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 1);
    }
}
