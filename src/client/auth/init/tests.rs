//! Exercises permission discovery and a subsequent authenticated dialog on a synthetic transport.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::discovery_closed;
use crate::{
    client::{
        Client,
        auth::integration::{Authorization, ChallengeAnswer, ChallengeHandler},
    },
    dialog::DialogConfig,
    field::security::tan::ChallengeDetails,
    parse_message,
    transport::Transport,
};

/// The permission probe accepts only documented discovery endings, not a
/// generally failing authentication with incidental method advertisements.
#[test]
fn permission_probe_rejects_mixed_failures_and_personal_data() {
    let permitted = "HIRMG:2:2+9800::Ended'HIRMS:3:2:4+3920::Allowed:900'";
    assert!(
        discovery_closed(&parse_message(permitted.as_bytes()).expect("feedback"))
            .expect("discovery abort")
    );
    for (status, accepted) in [("0020::OK+1040::New BPD", true), ("1040::New BPD", false)] {
        let wire = format!("HIRMG:2:2+{status}'HIRMS:3:2:4+3920::Allowed:900'");
        assert_eq!(
            discovery_closed(&parse_message(wire.as_bytes()).expect("feedback")).is_ok(),
            accepted
        );
    }
    for unexpected in [
        "HIRMS:4:2:3+9942::Bad PIN'",
        "HIUPD:4:6:4+data'",
        "HITAN:4:7:3+4++reference+Challenge'",
        "HIRMS:4:2:3+0030::Approve'",
    ] {
        let wire = format!("{permitted}{unexpected}");
        assert!(discovery_closed(&parse_message(wire.as_bytes()).expect("segments")).is_err());
    }
}

/// Verifies the display request before returning a synthetic TAN.
struct Approve;

impl ChallengeHandler for Approve {
    fn challenge<'a>(
        &'a mut self,
        details: &'a ChallengeDetails,
        decoupled: bool,
    ) -> ChallengeAnswer<'a> {
        assert!(!decoupled);
        assert_eq!(
            details.challenge.as_ref().expect("challenge").reveal(),
            "Approve login"
        );
        Box::pin(async { Ok(Some(Secret::new("123456".to_owned()))) })
    }
}

/// Responds to a permission probe, its end, a fresh login, and its continuation.
#[derive(Default)]
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let call = self.0.fetch_add(1, Ordering::SeqCst);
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
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:4+3920::Allowed:900'",
                    "HIBPA:4:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HITANS:5:7:4+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'"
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
                "HIRMG:2:2+0010::OK'HIRMS:3:2:5+0030::Approve'HITAN:4:7:5+4++ref+Approve login'",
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
                "HIRMG:2:2+0010::OK'HIRMS:3:2:5+3076::Exempt'HITAN:4:7:5+4++noref+nochallenge'HIUPA:5:4:4+12345+4+0'",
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
        }
        assert_eq!(
            trailer.de(2, 1),
            (call == 3).then_some(b"123456".as_slice())
        );
        let last = body.matches('\'').count() + 2;
        let profile = if function == "999" { 1 } else { 2 };
        let tail = format!(
            "+300+{reply_id}+{number}+{reply_id}:{number}'HNVSK:998:3+PIN:{profile}+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{last}:1+{number}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// No manual BPD preload or retransmission of identification is needed.
#[tokio::test]
async fn negotiates_method_before_issuing_login_tan() {
    let config = DialogConfig {
        bank_code: "10020030".into(),
        user_id: "12345".into(),
        pin: Secret::new("test".into()),
        system_id: None,
    };
    let mut client = Client::new(Peer::default(), config);
    client
        .set_authorization(Authorization::two_step(900, Box::new(Approve)).expect("function"))
        .expect("new client");
    client.login().await.expect("completed login");
    assert_eq!(client.capabilities().upd_version(), 4);
    assert_eq!(client.system_id(), Some("system"));
    assert_eq!(client.transport.0.load(Ordering::SeqCst), 6);
}
