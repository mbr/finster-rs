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
    },
    dialog::{DialogConfig, request::ResponseSegments},
    parse_message,
    segments::hk::Hkccs1,
    transport::Transport,
};

/// Snapshot from a synthetic login advertising a numeric TAN method.
const PARAMETERS: &str = concat!(
    "HITANS:3:7:4+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'",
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

/// Counts messages and verifies that the TAN is only in the second trailer.
#[derive(Default)]
struct Peer {
    /// Number of submitted messages.
    sent: AtomicUsize,
    /// Whether approval happens on a separate device.
    decoupled: bool,
}

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        tokio::task::yield_now().await;
        let n = self.sent.fetch_add(1, Ordering::Relaxed) + 1;
        let outer = parse_message(wire).expect("message");
        let signed = parse_message(outer[2].de(0, 0).expect("container")).expect("signed payload");
        let [signature, jobs @ .., trailer] = signed.as_slice() else {
            panic!("malformed signed message")
        };
        assert_eq!(signature.de(1, 0), Some(&b"900"[..]));
        let body = match (n, jobs) {
            (1, [transfer, hktan]) => {
                assert_eq!((transfer.seg_type(), hktan.seg_type()), ("HKCCS", "HKTAN"));
                assert_eq!(hktan.de(0, 0), Some(&b"4"[..]));
                assert_eq!(trailer.de(2, 1), None);
                if self.decoupled {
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
                assert_eq!(hktan.seg_type(), "HKTAN");
                assert_eq!(hktan.de(0, 0), Some(&b"2"[..]));
                assert_eq!(trailer.de(2, 1), Some(&b"123456"[..]));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+2++ref'"
            }
            _ => panic!("unexpected order or replay"),
        };
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:2+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:5:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Opens a synthetic business dialog with either interactive or app approval.
fn ready(app: Option<&str>, timeout: Duration) -> Client<Peer> {
    let decoupled = app.is_some();
    let mut client = Client::new(
        Peer {
            decoupled,
            ..Default::default()
        },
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
    let parameters = if let Some(delays) = app {
        PARAMETERS.replace(
            "ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'",
            &format!("APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:{delays}'"),
        )
    } else {
        PARAMETERS.to_owned()
    };
    client.capabilities =
        Capabilities::from_init(&parse_message(parameters.as_bytes()).expect("parameters"))
            .expect("capabilities");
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
            step.cancel();
            assert!(client.ensure_active().is_err());
        }
        assert_eq!(
            client.transport.sent.load(Ordering::Relaxed),
            if approve { 2 } else { 1 }
        );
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
