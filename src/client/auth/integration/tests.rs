//! Exercises the business authorization boundary against a scripted bank.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use sec::Secret;

use super::{Authorization, ChallengeAnswer, ChallengeHandler};
use crate::{
    client::{Client, Error, auth::AuthError, capabilities::Capabilities},
    dialog::DialogConfig,
    field::security::tan::ChallengeDetails,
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

/// Simulates an application approving or cancelling the displayed challenge.
struct Prompt(bool);

impl ChallengeHandler for Prompt {
    fn challenge<'a>(
        &'a mut self,
        details: &'a ChallengeDetails,
        decoupled: bool,
    ) -> ChallengeAnswer<'a> {
        if decoupled {
            return Box::pin(async { Ok(None) });
        }
        assert_eq!(
            details.challenge.as_ref().expect("challenge").reveal(),
            "Check amount"
        );
        Box::pin(async {
            if self.0 {
                Ok(Some(Secret::new("123456".into())))
            } else {
                Err(AuthError::Cancelled)
            }
        })
    }
}

/// Only an approved continuation yields a business receipt; cancellation must
/// disable the client rather than retrying the original transfer.
#[tokio::test]
async fn payment_is_sent_once_and_only_terminal_business_feedback_is_returned() {
    for (approve, decoupled) in [(true, false), (false, false), (true, true)] {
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
                    .with_handler(Box::new(Prompt(approve)))
                    .with_poll_timeout(Duration::from_millis(5)),
            )
            .expect("new client");
        let parameters = if decoupled {
            PARAMETERS.replace(
                "ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'",
                "APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:15:3::J'",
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
        let request = parse_message(b"HKCCS:3:1+I:B+desc+@1@x'").expect("order")[0]
            .decode_as::<Hkccs1>()
            .expect("transfer");
        let result = client.authorized_exchange(request).await;
        if decoupled {
            assert!(matches!(
                result,
                Err(Error::Authorization(AuthError::PollTimeout))
            ));
            assert!(client.ensure_active().is_err());
        } else if approve {
            let receipt = result.expect("payment completed");
            assert!(receipt.data.is_empty());
            assert_eq!(receipt.codes[0].message.code(), "0020");
            assert!(client.ensure_active().is_ok());
        } else {
            assert!(matches!(
                result,
                Err(Error::Authorization(AuthError::Cancelled))
            ));
            assert!(client.ensure_active().is_err());
        }
        assert_eq!(
            client.transport.sent.load(Ordering::Relaxed),
            if approve && !decoupled { 2 } else { 1 }
        );
    }
}
