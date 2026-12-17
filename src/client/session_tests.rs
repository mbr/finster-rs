//! Exercises synchronization-only dialogs and uncertain delivery without I/O.

use std::{
    convert::Infallible,
    future::{Future, pending},
    sync::atomic::{AtomicUsize, Ordering},
    task::{Context, Waker},
};

use sec::Secret;

use super::{Client, Error, login::LoginStep};
use crate::{
    dialog::{DialogConfig, DialogError},
    field::administration::feedback::Scope,
    parse_message,
    segments::hn::{Hnhbk3, Hnvsd1},
    transport::Transport,
};

/// Encodes an independent synthetic PIN/TAN response with a request reference.
fn frame(id: &str, number: u16, reference: u16, inner: &str) -> Vec<u8> {
    let key = "HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:12345678:tester:V:0:0+0'";
    let tail = format!(
        "+300+{id}+{number}+{id}:{reference}'{key}HNVSD:999:1+@{}@{inner}'HNHBS:{}:1+{number}'",
        inner.len(),
        2 + inner.matches('\'').count()
    );
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Checks that no business operation can continue a synchronization dialog.
#[derive(Default)]
struct Peer {
    /// Number of requests observed, including a request without a reply.
    count: AtomicUsize,
    /// Misbinds the request reference on the final close.
    stale: bool,
    /// Replaces the first reply's inner message with bank feedback.
    rejection: Option<&'static str>,
    /// Replaces the synchronization dialog's termination acknowledgment.
    sync_end: Option<&'static str>,
    /// Suspends the given request after observing its bytes.
    hang: Option<usize>,
}

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Infallible> {
        let n = self.count.fetch_add(1, Ordering::Relaxed);
        if self.hang == Some(n) {
            return pending().await;
        }
        let (id, number, reply_id, jobs): (_, _, _, &[&str]) = match n {
            0 => ("0", 1, "sync", &["HKIDN", "HKVVB", "HKSYN"]),
            1 => ("sync", 2, "sync", &["HKEND"]),
            2 => ("0", 1, "business", &["HKIDN", "HKVVB"]),
            3 => ("business", 2, "business", &["HKEND"]),
            _ => panic!("unexpected request after close"),
        };
        let outer = parse_message(bytes).expect("signed frame");
        let h = outer[0].decode_as::<Hnhbk3>().expect("header");
        assert_eq!((h.dialog_id.as_str(), h.message_number), (id, number));
        let payload = outer[2].decode_as::<Hnvsd1>().expect("container");
        let inner = parse_message(payload.data.reveal()).expect("inner message");
        assert!(
            inner[1..inner.len() - 1]
                .iter()
                .map(|s| s.seg_type())
                .eq(jobs.iter().copied())
        );
        assert_eq!(inner[0].seg_type(), "HNSHK");
        assert_eq!(inner[0].seg_num(), 2);
        assert_eq!(inner[0].de(1, 0), Some(b"999".as_slice()));
        let trailer = inner.last().expect("signature trailer");
        assert_eq!(trailer.seg_type(), "HNSHA");
        assert_eq!(trailer.de(2, 0), Some(b"test".as_slice()));
        if n == 0 {
            assert_eq!(inner[1].de(2, 0), Some(b"0".as_slice()));
            assert_eq!(inner[3].de(0, 0), Some(b"0".as_slice()));
        }
        if n == 2 {
            assert_eq!(inner[1].de(2, 0), Some(b"customer-system".as_slice()));
        }
        Ok(frame(
            reply_id,
            number,
            if self.stale && n == 3 { 1 } else { number },
            match n {
                0 => self
                    .rejection
                    .unwrap_or("HIRMG:2:2+0010::OK'HISYN:3:4:5+customer-system'"),
                1 => self
                    .sync_end
                    .unwrap_or("HIRMG:2:2+0010::OK'HIRMS:3:2:3+0100::Closed'"),
                2 => "HIRMG:2:2+0010::OK'",
                _ => "HIRMG:2:2+0100::Closed'",
            },
        ))
    }
}

/// Creates a new unsynchronized test client.
fn client(peer: Peer) -> Client<Peer> {
    Client::new(peer, config())
}

/// Supplies synthetic identification and signing parameters.
fn config() -> DialogConfig {
    DialogConfig {
        bank_code: "12345678".into(),
        user_id: "tester".into(),
        pin: Secret::new("test".into()),
        system_id: None,
    }
}

/// Keeps credentials and caller-supplied transport state out of diagnostics.
#[test]
fn client_debug_only_shows_lifecycle_state() {
    assert_eq!(
        format!("{:?}", client(Peer::default())),
        "Client { state: New, .. }"
    );
}

#[tokio::test]
async fn sync_then_reinitialize_and_refuse_stale_close() {
    for stale in [false, true] {
        let mut c = client(Peer {
            stale,
            ..Peer::default()
        });
        assert!(matches!(
            c.login().await.expect("synchronization and initialization"),
            LoginStep::Ready(_)
        ));
        assert_eq!(c.system_id(), Some("customer-system"));
        assert_eq!(c.close().await.is_err(), stale);
        for error in [
            c.close().await.expect_err("closed"),
            c.login().await.expect_err("closed"),
        ] {
            assert!(matches!(
                (stale, error),
                (true, Error::Poisoned) | (false, Error::State)
            ));
        }
        assert_eq!(c.transport.count.load(Ordering::Relaxed), 4);
    }
}

/// A standalone sync stops at confirmed end, even with method advertisements.
#[tokio::test]
async fn standalone_sync_closes_without_selecting_a_method() {
    let mut c = client(Peer {
        rejection: Some(
            "HIRMG:2:2+0010::OK'HISYN:3:4:5+customer-system'HIRMS:4:2:4+3920::Allowed:920'",
        ),
        ..Peer::default()
    });
    c.synchronize_system_id().await.expect("confirmed sync");
    assert_eq!(c.system_id(), Some("customer-system"));
    assert_eq!(c.steps.state(), super::session::State::Closed);
    assert!(matches!(c.login().await, Err(Error::State)));
    assert!(matches!(c.synchronize_system_id().await, Err(Error::State)));
    assert_eq!(c.transport.count.load(Ordering::Relaxed), 2);
}

/// The bank can abort on the signature before processing any order, including
/// `HKSYN`. Neither bank text nor parameters belong in the diagnostic.
#[tokio::test]
async fn sync_reports_a_signature_rejection_without_retrying() {
    for inner in [
        "HIRMG:2:2+9800::Abort'HIRMS:3:2:2+9040::Rejected'",
        "HIRMG:2:2+9800::private-reason'HIRMS:3:2:2+9040::private-detail:private-token'",
    ] {
        let mut c = client(Peer {
            rejection: Some(inner),
            ..Peer::default()
        });
        let error = c
            .synchronize_system_id()
            .await
            .expect_err("signature rejected");
        assert!(matches!(&error, Error::BankRejected { .. }));
        assert!(
            error
                .feedback()
                .iter()
                .map(|f| (f.scope, f.entry.message.code()))
                .eq([(Scope::Message, "9800"), (Scope::Segment(2), "9040")])
        );
        assert!(!format!("{error} {error:?}").contains("private"));
        assert_eq!(c.system_id(), None);
        assert!(matches!(
            c.synchronize_system_id().await,
            Err(Error::Poisoned)
        ));
        assert_eq!(c.transport.count.load(Ordering::Relaxed), 1);
    }
}

/// The signature is never a job. An abort cannot excuse an unrelated
/// reference, a success bound to the signature or data supplied for it.
#[tokio::test]
async fn sync_preserves_reference_errors_even_on_abort() {
    for (inner, reference) in [
        ("HIRMG:2:2+9800::Abort'HIRMS:3:2:9+9040::Rejected'", Some(9)),
        (
            "HIRMG:2:2+9800::Abort'HIRMS:3:2:2+9040::Rejected'HIRMS:4:2:9+9210::Invalid'",
            Some(2),
        ),
        (
            "HIRMG:2:2+9800::Abort'HIRMS:3:2:2+9040::Rejected'HISYN:4:4:2+wrong'",
            Some(2),
        ),
        (
            "HIRMG:2:2+0010::OK'HIRMS:3:2:2+0020::OK'HISYN:4:4:5+wrong'",
            None,
        ),
    ] {
        let mut c = client(Peer {
            rejection: Some(inner),
            ..Peer::default()
        });
        let error = c
            .synchronize_system_id()
            .await
            .expect_err("invalid reference");
        if let Some(reference) = reference {
            assert!(matches!(
                error,
                Error::Dialog(DialogError::InvalidReferences { .. })
            ));
            let feedback = error.feedback();
            assert_eq!(feedback[0].scope, Scope::Message);
            assert_eq!(feedback[0].entry.message.code(), "9800");
            assert_eq!(feedback[1].scope, Scope::Segment(reference));
            assert_eq!(feedback[1].entry.message.text(), Some("Rejected"));
        } else {
            assert!(matches!(
                error,
                Error::Dialog(DialogError::InconsistentFrame)
            ));
        }
        assert_eq!(c.system_id(), None);
        assert!(matches!(c.login().await, Err(Error::Poisoned)));
        assert_eq!(c.transport.count.load(Ordering::Relaxed), 1);
    }
}

/// Only an absent configured ID requests synchronization.
#[tokio::test]
async fn standalone_sync_refuses_configured_ids_before_io() {
    for id in ["existing", "0", ""] {
        let mut c = Client::new(
            Peer::default(),
            DialogConfig {
                system_id: Some(id.into()),
                ..config()
            },
        );
        assert!(matches!(c.synchronize_system_id().await, Err(Error::State)));
        assert_eq!(c.steps.state(), super::session::State::New);
        assert_eq!(c.transport.count.load(Ordering::Relaxed), 0);
    }
}

/// Permission feedback cannot replace a bound system ID, and a close must
/// acknowledge termination without returning any new data.
#[tokio::test]
async fn incomplete_sync_or_ambiguous_end_never_opens_a_business_dialog() {
    for (rejection, sync_end, calls) in [
        (
            Some("HIRMG:2:2+0020::OK'HIRMS:3:2:4+3920::Allowed:920'"),
            None,
            1,
        ),
        (
            None,
            Some("HIRMG:2:2+0100::Ended'HISYN:3:4:3+unexpected'"),
            2,
        ),
        (Some("HIRMG:2:2+0010::OK'HISYN:3:4:4+misbound'"), None, 1),
        (None, Some("HIRMG:2:2+0010::OK'"), 2),
        (
            None,
            Some("HIRMG:2:2+0010::OK'HIRMS:3:2:4+0100::Closed'"),
            2,
        ),
    ] {
        for standalone in [false, true] {
            let mut c = client(Peer {
                rejection,
                sync_end,
                ..Peer::default()
            });
            if standalone {
                assert!(c.synchronize_system_id().await.is_err());
            } else {
                assert!(c.login().await.is_err());
            }
            assert_eq!(c.steps.state(), super::session::State::Poisoned);
            assert!(matches!(c.login().await, Err(Error::Poisoned)));
            assert!(matches!(
                c.synchronize_system_id().await,
                Err(Error::Poisoned)
            ));
            assert!(matches!(c.close().await, Err(Error::Poisoned)));
            assert_eq!(c.transport.count.load(Ordering::Relaxed), calls);
        }
    }
}

/// Keep the original groups and positional fields even after dropping the client.
#[tokio::test]
async fn bank_denial_preserves_scoped_feedback_in_wire_order() {
    let mut c = client(Peer {
        rejection: Some(concat!(
            "HIRMG:2:2+9050::Rejected'",
            "HIRMS:3:2:4+9380:2,1:private reason:first::last+3090::private-token'",
            "HIRMS:4:2:3+9210::Detail+9210::Detail'",
        )),
        ..Peer::default()
    });
    let err = c.login().await.expect_err("denied");
    assert!(matches!(err, Error::NotAllowed { .. }));
    assert!(matches!(c.login().await, Err(Error::Poisoned)));
    drop(c);
    let display = format!("{err} {err:?} {:?}", err.feedback());
    assert!(!display.contains("private") && !display.contains("first"));
    let entries = err.feedback();
    assert!(
        entries
            .iter()
            .map(|f| (f.scope, f.entry.message.code()))
            .eq([
                (Scope::Message, "9050"),
                (Scope::Segment(4), "9380"),
                (Scope::Segment(4), "3090"),
                (Scope::Segment(3), "9210"),
                (Scope::Segment(3), "9210"),
            ])
    );
    assert_eq!(entries[0].entry.message.text(), Some("Rejected"));
    assert_eq!(entries[1].entry.message.text(), Some("private reason"));
    assert_eq!(entries[1].entry.element.as_deref(), Some("2,1"));
    assert_eq!(entries[1].entry.parameters, ["first", "", "last"]);
    assert!(entries[2].entry.message.text().is_none());
    assert_eq!(
        entries[2]
            .entry
            .message
            .push_token()
            .expect("protected credential")
            .reveal(),
        "private-token"
    );
    assert_eq!(entries[3], entries[4]);
}

/// Cancellation while awaiting dialog end cannot be mistaken for success.
#[tokio::test]
async fn dropping_sync_end_does_not_enable_a_retry() {
    let mut c = client(Peer {
        hang: Some(1),
        ..Peer::default()
    });
    {
        let mut sync = std::pin::pin!(c.synchronize_system_id());
        assert!(
            sync.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
    }
    assert_eq!(c.steps.state(), super::session::State::Poisoned);
    assert!(matches!(
        c.synchronize_system_id().await,
        Err(Error::Poisoned)
    ));
    assert_eq!(c.transport.count.load(Ordering::Relaxed), 2);
}

#[tokio::test]
async fn dropping_a_sent_request_does_not_enable_a_retry() {
    let mut c = client(Peer {
        hang: Some(0),
        ..Peer::default()
    });
    {
        let mut login = std::pin::pin!(c.login());
        assert!(
            login
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
    }
    assert!(matches!(c.login().await, Err(Error::Poisoned)));
    assert!(matches!(c.close().await, Err(Error::Poisoned)));
    assert_eq!(c.transport.count.load(Ordering::Relaxed), 1);
}
