//! Exercises permission discovery and a subsequent authenticated dialog on a synthetic transport.

mod legacy;
mod status;

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::discovery_closed;
use crate::{
    client::{
        Client, Error,
        auth::{AuthError, integration::Authorization},
        login::LoginStep,
    },
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// The permission probe accepts only documented discovery endings, not a
/// generally failing authentication with incidental method advertisements.
#[test]
fn permission_probe_rejects_mixed_failures_and_personal_data() {
    let permitted = "HIRMG:2:2+9800::Ended'HIRMS:3:2:4+3920::Allowed:900'";
    assert!(
        discovery_closed(&parse_message(permitted.as_bytes()).expect("feedback"), 4)
            .expect("discovery abort")
    );
    for (status, accepted) in [("0020::OK+1040::New BPD", true), ("1040::New BPD", false)] {
        let wire = format!("HIRMG:2:2+{status}'HIRMS:3:2:4+3920::Allowed:900'");
        assert_eq!(
            discovery_closed(&parse_message(wire.as_bytes()).expect("feedback"), 4).is_ok(),
            accepted
        );
    }
    for unexpected in [
        "HIRMS:4:2:3+9942::Bad PIN'",
        "HIRMS:4:2:3+9800::Ended'",
        "HIRMS:4:2:3+1040::New BPD'",
        "XITSTS:4:1:3+opaque'",
        "HIKOM:4:4:3+wrong'",
        "HIUPD:4:6:4+data'",
        "HITAN:4:7:3+4++reference+Challenge'",
        "HIRMS:4:2:3+0030::Approve'",
    ] {
        let wire = format!("{permitted}{unexpected}");
        assert!(discovery_closed(&parse_message(wire.as_bytes()).expect("segments"), 4).is_err());
    }
}

/// Sparda includes PIN validity on `HKVVB` alongside the permission list.
/// It neither acknowledges the probe nor cancels a denial.
#[test]
fn permission_probe_allows_pin_notice_without_counting_it_as_success() {
    let probe = |feedback: &str| {
        let wire = format!("HIRMG:2:2+3060::Warnings'HIRMS:3:2:4+3920::Allowed:900+{feedback}'");
        discovery_closed(&parse_message(wire.as_bytes()).expect("feedback"), 4)
    };
    assert!(!probe("0901::Valid+0020::OK").expect("acknowledged probe"));
    for wrong in [
        "0901::Valid",
        "0901::Valid+0020::OK+9942::Rejected",
        "0900::Valid+0020::OK",
        "0902::Unknown+0020::OK",
    ] {
        assert!(probe(wrong).is_err());
    }
}

/// Responds to a permission probe, its end, a fresh login, and its continuation.
#[derive(Default)]
struct Peer {
    /// Number of messages sent, including dialog ends.
    calls: AtomicUsize,
    /// Overrides the initial synchronization challenge.
    sync: Option<&'static str>,
    /// Overrides the final business login response.
    login: Option<&'static str>,
}

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        let outer = parse_message(request).expect("outer message");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("payload");
        let (function, jobs, request_id, reply_id, number, body) = match call {
            0 => (
                "999",
                &["HKIDN", "HKVVB"][..],
                "0",
                "probe",
                1,
                concat!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:4+3920::Allowed:900+3050::Parameters follow'",
                    "HIBPA:4:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HITANS:5:7:4+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:J:0:0:N:N:00:0:N:1'",
                    "HIKIM:6:2+News+Opening hours'"
                ),
            ),
            1 => (
                "999",
                &["HKEND"][..],
                "probe",
                "probe",
                2,
                "HIRMG:2:2+0100::Ended'",
            ),
            2 => (
                "900",
                &["HKIDN", "HKVVB", "HKTAN", "HKSYN"][..],
                "0",
                "sync",
                1,
                self.sync.unwrap_or(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:5+0030::Approve'HITAN:4:7:5+4++ref+Approve login'",
                ),
            ),
            3 => (
                "900",
                &["HKTAN"][..],
                "sync",
                "sync",
                2,
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Done'HITAN:4:7:3+2++ref'HISYN:5:4:6+system'",
            ),
            4 => (
                "900",
                &["HKEND"][..],
                "sync",
                "sync",
                3,
                "HIRMG:2:2+0100::Ended'",
            ),
            5 => (
                "900",
                &["HKIDN", "HKVVB", "HKTAN"][..],
                "0",
                "business",
                1,
                self.login.unwrap_or(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:5+3076::Exempt'HITAN:4:7:5+4++noref+nochallenge'HIUPA:5:4:4+12345+4+0'",
                ),
            ),
            _ => panic!("unexpected request"),
        };
        let [signature, orders @ .., trailer] = inner.as_slice() else {
            panic!("missing signature")
        };
        assert_eq!(signature.de(1, 0), Some(function.as_bytes()));
        assert_eq!(outer[0].de(2, 0), Some(request_id.as_bytes()));
        assert_eq!(outer[0].de(3, 0), Some(number.to_string().as_bytes()));
        assert!(orders.iter().map(|s| s.seg_type()).eq(jobs.iter().copied()));
        if call == 2 {
            assert_eq!(orders[2].de(1, 0), Some(b"HKIDN".as_slice()));
        } else if call == 3 {
            assert_eq!(orders[0].de(0, 0), Some(b"2".as_slice()));
            assert_eq!(orders[0].de(4, 0), Some(b"ref".as_slice()));
        }
        assert_eq!(
            trailer.de(2, 1),
            (call == 3).then_some(b"123456".as_slice())
        );
        Ok(response(
            reply_id,
            number,
            if function == "999" { 1 } else { 2 },
            body,
        ))
    }
}

/// Frames a synthetic reply independently of the dialog encoder.
fn response(reply_id: &str, number: usize, profile: u8, body: &str) -> Vec<u8> {
    let last = body.matches('\'').count() + 2;
    let tail = format!(
        "+300+{reply_id}+{number}+{reply_id}:{number}'HNVSK:998:3+PIN:{profile}+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{last}:1+{number}'",
        body.len()
    );
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Allows exactly one identification with the caller's cached ID.
struct Once(&'static str, AtomicUsize);

impl Transport for Once {
    type Error = Infallible;
    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Infallible> {
        assert_eq!(self.1.fetch_add(1, Ordering::SeqCst), 0);
        let outer = parse_message(bytes).expect("frame");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("payload");
        assert!(
            inner
                .iter()
                .map(|s| s.seg_type())
                .eq(["HNSHK", "HKIDN", "HKVVB", "HNSHA"])
        );
        assert_eq!(inner[0].de(1, 0), Some(b"999".as_slice()));
        assert_eq!(inner[1].de(2, 0), Some(b"owned".as_slice()));
        Ok(response("login", 1, 1, self.0))
    }
}

/// Supplies the synthetic identity shared by the login peers.
fn config(system_id: Option<&str>) -> DialogConfig {
    DialogConfig {
        bank_code: "10020030".into(),
        user_id: "12345".into(),
        pin: Secret::new("test".into()),
        system_id: system_id.map(str::to_owned),
    }
}

/// A cached ID allows one identification; success requires personalized data.
#[tokio::test]
async fn cached_pin_login_requires_positive_personalized_reply() {
    for (body, accepted) in [
        ("HIRMG:2:2+0020::OK'HIUPA:3:4:4+12345+4+0'", true),
        (
            "HIRMG:2:2+0020::OK'HIRMS:3:2:4+3920::Allowed:999'HIUPA:4:4:4+12345+4+0'",
            true,
        ),
        ("HIRMG:2:2+0020::OK'", false),
    ] {
        let mut client = Client::new(Once(body, AtomicUsize::default()), config(Some("owned")));
        match client.login().await {
            Ok(LoginStep::Ready(_)) => assert!(accepted),
            Err(_) => assert!(!accepted),
            Ok(_) => panic!("unexpected login challenge"),
        }
        if accepted {
            assert_eq!(client.capabilities().upd_version(), 4);
        }
        assert!(matches!(
            (accepted, client.login().await),
            (true, Err(Error::State)) | (false, Err(Error::Poisoned))
        ));
        assert_eq!(client.transport.1.load(Ordering::SeqCst), 1);
    }
}

/// A permission list does not cancel a rejection on another segment.
#[tokio::test]
async fn cached_login_retains_rejection_alongside_permissions() {
    let body = concat!(
        "HIRMG:2:2+9800::Ended'",
        "HIRMS:3:2:3+9942::Signature rejected'",
        "HIRMS:4:2:4+3920::Allowed:921'",
    );
    let mut client = Client::new(Once(body, AtomicUsize::default()), config(Some("owned")));
    let error = client.login().await.expect_err("login rejected");
    assert!(matches!(error, Error::BankRejected { .. }));
    assert_eq!(
        error.feedback()[1].entry.message.text(),
        Some("Signature rejected")
    );
    assert_eq!(error.feedback()[2].entry.parameters, ["921"]);
    assert_eq!(client.transport.1.load(Ordering::SeqCst), 1);
}

/// Starts without a system ID and requests the peer's interactive method.
fn two_step(peer: Peer) -> Client<Peer> {
    let mut client = Client::new(peer, config(None));
    client
        .set_authorization(Authorization::two_step(900).expect("function"))
        .expect("new client");
    client
}

/// Even when the method allows cancellation, sync cannot solicit a TAN for it.
#[tokio::test]
async fn sync_correction_never_yields_a_login_prompt() {
    let mut client = two_step(Peer {
        sync: Some(concat!(
            "HIRMG:2:2+0010::OK+3060::Warnings'",
            "HIRMS:3:2:3+0030::Approve+3030::Corrected'HITAN:4:7:5+4++ref+Approve login'",
        )),
        ..Default::default()
    });
    assert!(matches!(
        client.login().await,
        Err(Error::Authorization(AuthError::Feedback(3030)))
    ));
    assert_eq!(client.system_id(), None);
    assert!(matches!(client.login().await, Err(Error::Poisoned)));
    assert_eq!(client.transport.calls.load(Ordering::SeqCst), 3);
}

/// Sparda acknowledges initialization on `HKVVB` when it waives approval.
#[tokio::test]
async fn exempt_login_accepts_settings_acknowledgment() {
    let mut client = two_step(Peer {
        login: Some(concat!(
            "HIRMG:2:2+3060::Warnings'",
            "HIRMS:3:2:4+3050::UPD+3050::BPD+3920::Allowed:900+0901::Valid PIN+0020::OK'",
            "HIRMS:4:2:5+3076::Exempt'",
            "HIBPA:5:3:4+4+280:10020030+Bank+1+1:2:3+300+100'",
            "HITANS:6:7:4+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:J:0:0:N:N:00:0:N:1'",
            "HIUPA:7:4:4+12345+5+0'HIUPD:8:6:4+01::280:10020030++12345+++Holder'",
            "HITAN:9:7:5+4++noref+nochallenge'",
        )),
        ..Default::default()
    });
    let LoginStep::EnterTan(step) = client.login().await.expect("sync challenge") else {
        panic!("expected sync TAN")
    };
    let LoginStep::Ready(caps) = step
        .submit(Secret::new("123456".into()))
        .await
        .expect("exempt login")
    else {
        panic!("unexpected login challenge")
    };
    assert_eq!(caps.bpd_version(), 4);
    assert_eq!(caps.upd_version(), 5);
    assert_eq!(caps.accounts().count(), 1);
    assert_eq!(client.transport.calls.load(Ordering::SeqCst), 6);
}

/// A waiver or an acknowledgment of HKTAN alone is not a login result.
#[tokio::test]
async fn exempt_login_needs_independent_identification_feedback() {
    for login in [
        "HIRMG:2:2+3076::Exempt'HITAN:3:7:5+4++noref+nochallenge'",
        "HIRMG:2:2+3076::Exempt'HIRMS:3:2:5+0020::OK'HITAN:4:7:5+4++noref+nochallenge'",
    ] {
        let mut client = two_step(Peer {
            login: Some(login),
            ..Default::default()
        });
        let LoginStep::EnterTan(step) = client.login().await.expect("sync challenge") else {
            panic!("expected sync TAN")
        };
        assert!(matches!(
            step.submit(Secret::new("123456".into())).await,
            Err(Error::Authorization(AuthError::Unexpected(
                "missing initialization acknowledgment"
            )))
        ));
        assert!(matches!(client.close().await, Err(Error::Poisoned)));
        assert_eq!(client.transport.calls.load(Ordering::SeqCst), 6);
    }
}

/// Returns a device inventory under an exemption without a login result.
#[derive(Default)]
struct InventoryPeer(AtomicUsize);

impl Transport for InventoryPeer {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let outer = parse_message(request).expect("message");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("orders");
        Ok(match self.0.fetch_add(1, Ordering::Relaxed) {
            0 => response(
                "probe",
                1,
                1,
                concat!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:4+3920::Allowed:921'",
                    "HIBPA:4:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HITANS:5:7:4+1+1+1+N:N:0:921:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:2:N:N:00:2:N:9:2:15:3::J'",
                ),
            ),
            1 => response("probe", 2, 1, "HIRMG:2:2+0100::Closed'"),
            2 => {
                assert_eq!(inner[3].seg_type(), "HKTAN");
                assert_eq!(inner[3].de(1, 0), Some(b"HKTAB".as_slice()));
                response(
                    "media",
                    1,
                    2,
                    concat!(
                        "HIRMG:2:2+3076::Exempt'HITAN:3:7:5+4++noref+nochallenge'",
                        "HITAB:4:5:5+0+B:1:921:::::::::::Phone+B:1:921:::::::::::Tablet'",
                    ),
                )
            }
            3 => {
                assert_eq!(inner[1].seg_type(), "HKEND");
                response("media", 2, 2, "HIRMG:2:2+0100::Closed'")
            }
            _ => panic!("login before device selection"),
        })
    }
}

/// The inventory dialog can return names without authorizing business jobs.
#[tokio::test]
async fn inventory_exemption_only_allows_device_selection() {
    let mut client = Client::new(InventoryPeer::default(), config(Some("owned")));
    let LoginStep::ChooseDevice(step) = client.login().await.expect("inventory") else {
        panic!("expected a device selection")
    };
    assert_eq!(step.candidates().len(), 2);
    drop(step);
    assert!(matches!(client.close().await, Err(Error::Poisoned)));
    assert_eq!(client.transport.0.load(Ordering::Relaxed), 4);
}

/// No manual BPD preload or retransmission of identification is needed.
#[tokio::test]
async fn negotiates_method_before_issuing_login_tan() {
    for answer in [Some("123456"), Some("abc123"), None] {
        let mut client = two_step(Peer::default());
        let LoginStep::EnterTan(step) = client.login().await.expect("login challenge") else {
            panic!("expected a TAN prompt")
        };
        assert_eq!(
            step.details()
                .challenge
                .as_ref()
                .expect("challenge")
                .reveal(),
            "Approve login"
        );
        if let Some(tan) = answer {
            match step.submit(Secret::new(tan.to_owned())).await {
                Ok(LoginStep::Ready(_)) => assert_eq!(tan, "123456"),
                Err(Error::Authorization(AuthError::InvalidTan)) => assert_eq!(tan, "abc123"),
                _ => panic!("unexpected TAN result"),
            }
        } else {
            drop(step);
        }
        if answer == Some("123456") {
            assert_eq!(client.capabilities().upd_version(), 4);
            assert_eq!(client.system_id(), Some("system"));
            assert_eq!(client.accounts().count(), 0);
            assert_eq!(client.transport.calls.load(Ordering::SeqCst), 6);
        } else {
            assert!(matches!(client.close().await, Err(Error::Poisoned)));
            assert!(matches!(client.login().await, Err(Error::Poisoned)));
            assert_eq!(client.transport.calls.load(Ordering::SeqCst), 3);
        }
    }
}
