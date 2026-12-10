//! Exercises the business authorization boundary against a scripted bank.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::{Authorization, ChallengeAnswer, ChallengeHandler, MediumAnswer, MediumSelector};
use crate::{
    client::{Client, Error, auth::AuthError, capabilities::Capabilities},
    dialog::DialogConfig,
    field::security::tan::ChallengeDetails,
    parse_message,
    segments::hk::Hkccs1,
    transport::Transport,
};

/// Returns the index supplied by a synthetic user interface.
struct Pick(usize);

impl MediumSelector for Pick {
    fn select_medium<'a>(&'a mut self, _: &'a [Secret<String>]) -> MediumAnswer<'a> {
        Box::pin(async { Ok(self.0) })
    }
}

/// A chooser cannot authorize an unknown index, an ambiguous wire name or a
/// substitution for an unavailable configured device.
#[tokio::test]
async fn selector_cannot_override_inventory_constraints() {
    let names = ["Tablet", "Phone", "Tablet"].map(|s| Secret::new(s.to_owned()));
    for i in [3, 0, 2] {
        let mut auth = Authorization::default().with_medium_selector(Box::new(Pick(i)));
        assert!(matches!(
            auth.choose_medium(&names, false).await,
            Err(AuthError::MediumSelectionRequired { .. })
        ));
    }
    let mut auth = Authorization::default()
        .with_medium_selector(Box::new(Pick(1)))
        .with_medium(Secret::new("Missing".into()));
    assert!(matches!(
        auth.choose_medium(&names, false).await,
        Err(AuthError::MediumSelectionRequired { .. })
    ));
}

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
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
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
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0030::Authorization required'HITAN:4:7:4+4++ref+Check amount'"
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
        assert!(!decoupled);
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
    for approve in [true, false] {
        let mut client = Client::new(
            Peer::default(),
            DialogConfig {
                user_id: "12345".into(),
                bank_code: "10020030".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        client
            .set_authorization(
                Authorization::two_step(900, Box::new(Prompt(approve))).expect("function"),
            )
            .expect("new client");
        client.capabilities =
            Capabilities::from_init(&parse_message(PARAMETERS.as_bytes()).expect("parameters"))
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
        if approve {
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
            client.transport.0.load(Ordering::Relaxed),
            if approve { 2 } else { 1 }
        );
    }
}
