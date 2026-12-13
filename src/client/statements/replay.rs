//! Replays electronic statement applications against a synthetic bank.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use sec::Secret;

use super::enrollment::{Outcome, Pending};
use crate::{
    client::{Client, Error, capabilities::AccountId, login::LoginStep, operation::Step},
    dialog::DialogConfig,
    field::schema::codes::CustomerDecision,
    parse_message,
    transport::Transport,
};

/// One dialog advertising electronic statements.
#[derive(Clone)]
struct Peer {
    /// Number of requests received, including login.
    calls: Arc<AtomicUsize>,
    /// Formatting and declaration flags for `HIEKBS`.
    flags: &'static str,
    /// Correlated response to the application.
    reply: &'static str,
    /// Exact declaration expected after customer review.
    declaration: &'static [u8],
    /// Correlated feedback on the declaration.
    feedback: &'static str,
}

impl Default for Peer {
    fn default() -> Self {
        Self {
            calls: Arc::default(),
            flags: "N:J",
            reply: "HIRMS:3:2:3+0010::OK'HIEKB:4:1:3+Terms ?+ fees+@3@abc+R1'",
            declaration: b"HKWEK:3:1+3++@3@abc+R1'",
            feedback: "HIRMS:3:2:3+0010::Entgegengenommen'",
        }
    }
}

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let outer = parse_message(request).expect("signed envelope");
        let inner = parse_message(outer[2].de(0, 0).expect("message body")).expect("signed orders");
        assert_eq!(outer[0].de(3, 0), Some(n.to_string().as_bytes()));
        assert_eq!(inner[0].seg_type(), "HNSHK");
        let body = match n {
            1 => {
                assert_eq!(inner[1].seg_type(), "HKIDN");
                format!(
                    concat!(
                        "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                        "HIEKBS:4:1:4+1+1+1+{}'HIWEKS:5:1:4+1+1+1+N'",
                        "HIPINS:6:1:4+1+1+0+:::::HKEKB:N:HKWEK:N'HIUPA:7:4:4+12345+4+0'",
                        "HIUPD:8:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKEKB:1+HKWEK:1'"
                    ),
                    self.flags
                )
            }
            2 => {
                assert_eq!(inner[1].seg_type(), "HKEKB");
                assert_eq!(inner[1].de(0, 2), Some(&b"1234567"[..]));
                self.reply.to_owned()
            }
            3 => {
                let expected = parse_message(self.declaration).expect("expected declaration");
                assert_eq!(inner[1..inner.len() - 1], expected[..]);
                self.feedback.to_owned()
            }
            4 => {
                assert_eq!(inner[1].seg_type(), "HKEND");
                "HIRMS:3:2:3+0100::Closed'".to_owned()
            }
            _ => panic!("unexpected order or retry"),
        };
        let body = format!("HIRMG:2:2+0010::OK'{body}");
        let trailer = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Opens a synthetic dialog and selects its only account.
async fn login(peer: &Peer) -> (Client<Peer>, AccountId) {
    let mut client = Client::new(
        peer.clone(),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("initialization"),
        LoginStep::Ready(_)
    ));
    let id = *client
        .capabilities()
        .accounts()
        .next()
        .expect("advertised account")
        .0;
    (client, id)
}

/// Stops after the application, before any declaration is sent.
async fn review(client: &mut Client<Peer>, id: AccountId) -> Pending<'_, Peer> {
    let Outcome::Review(pending) = client.enroll_statements(&id).await.expect("application") else {
        panic!("missing mandatory review");
    };
    pending
}

/// A declaration must bind the decision to the original code or exact text.
#[tokio::test]
async fn review_relays_only_the_decision_and_preserves_the_terms() {
    for (peer, decision) in [
        (
            Peer {
                declaration: b"HKWEK:3:1+2++@3@abc+R1'",
                ..Peer::default()
            },
            CustomerDecision::Rejected,
        ),
        (
            Peer {
                reply: "HIRMS:3:2:3+0010::OK'HIEKB:4:1:3+Terms ?+ fees++R2'",
                declaration: b"HKWEK:3:1+3+Terms ?+ fees++R2'",
                ..Peer::default()
            },
            CustomerDecision::Cancelled,
        ),
    ] {
        let (mut client, id) = login(&peer).await;
        let pending = review(&mut client, id).await;
        assert_eq!(peer.calls.load(Ordering::SeqCst), 2);
        let terms = pending.terms().clone();
        assert_eq!(terms.text, "Terms + fees");
        assert!(!terms.structured);
        let result = pending
            .decide(decision)
            .await
            .expect("declaration accepted");
        assert_eq!(result.terms, terms);
        assert_eq!(result.decision, Some(decision));
        assert_eq!(peer.calls.load(Ordering::SeqCst), 3);
        client.ensure_active().expect("declaration completed");
    }
}

/// Cancels with the bank's code and keeps the dialog usable after confirmation.
#[tokio::test]
async fn cancel_enrollment() {
    let peer = Peer::default();
    let (mut client, id) = login(&peer).await;
    let pending = review(&mut client, id).await;
    let terms = pending.terms().clone();
    let Step::Complete(result) = pending.cancel().start().await.expect("declaration") else {
        panic!("unexpected challenge");
    };
    assert_eq!(result.terms, terms);
    assert_eq!(result.decision, Some(CustomerDecision::Cancelled));
    client.close().await.expect("dialog resumed");
    assert_eq!(peer.calls.load(Ordering::SeqCst), 4);
}

/// Informational terms are returned without asking for a decision.
#[tokio::test]
async fn application_without_declaration_completes_immediately() {
    let peer = Peer {
        flags: "J:N",
        ..Peer::default()
    };
    let (mut client, id) = login(&peer).await;
    let Outcome::Complete(result) = client.enroll_statements(&id).await.expect("application")
    else {
        panic!("unexpected review");
    };
    assert_eq!(result.terms.text, "Terms + fees");
    assert!(result.terms.structured);
    assert_eq!(result.decision, None);
    assert_eq!(peer.calls.load(Ordering::SeqCst), 2);
    client.ensure_active().expect("application completed");
}

/// Dropping either the review or its unpolled cancellation is local only.
#[tokio::test]
async fn abandoning_review_is_local_and_disables_the_dialog() {
    for cancel in [true, false] {
        let peer = Peer::default();
        let (mut client, id) = login(&peer).await;
        let pending = review(&mut client, id).await;
        if cancel {
            drop(pending.cancel().start());
        } else {
            drop(pending);
        }
        assert!(matches!(client.close().await, Err(Error::Poisoned)));
        assert_eq!(peer.calls.load(Ordering::SeqCst), 2);
    }
}

/// Partial replies cannot produce a review or a successful receipt.
#[tokio::test]
async fn incomplete_responses_are_not_replayed() {
    let peer = Peer {
        reply: "HIRMS:3:2:3+3040::More'HIEKB:4:1:3+Terms'",
        ..Peer::default()
    };
    let (mut client, id) = login(&peer).await;
    assert!(matches!(
        client.enroll_statements(&id).await,
        Err(Error::Protocol(_))
    ));
    assert_eq!(peer.calls.load(Ordering::SeqCst), 2);

    let peer = Peer {
        feedback: "HIRMS:3:2:3+0010::OK+3040::More'",
        ..Peer::default()
    };
    let (mut client, id) = login(&peer).await;
    let pending = review(&mut client, id).await;
    assert!(matches!(pending.cancel().await, Err(Error::Protocol(_))));
    assert!(matches!(client.close().await, Err(Error::Poisoned)));
    assert_eq!(peer.calls.load(Ordering::SeqCst), 3);
}
