//! Exercises verified single transfers, including continuation references.

use std::{
    convert::Infallible,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

use sec::Secret;

use crate::{
    client::{
        Client, Error,
        auth::integration::Authorization,
        capabilities::Capabilities,
        operation::Step,
        payments::transfers::euro::{EuroTransfer, Outcome},
    },
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// One debtor, one permitted method and a required payee check.
const PARAMETERS: &str = concat!(
    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
    "HICCSS:4:1:4+1+1+1'HISPAS:5:1:4+1+1+1+J:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.09'",
    "HIPINS:6:1:4+1+1+0+:::::HKCCS:J:HKSPA:N:HKVPP:N:HKVPA:N'HIUPA:7:4:4+12345+4+0'",
    "HIUPD:8:6:4+123::280:10020030++12345+1+EUR+Holder++Giro++HKCCS:1+HKSPA:1'",
    "HITANS:9:7:4+1+1+1+N:N:0:900:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:0:0::J'",
    "HIRMS:10:2:4+3920::Allowed:900'",
    "HIVPPS:11:1:4+1+1+0+0:N:S:J:J:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.002.001.10:HKCCS'HIVPAS:12:1:4+1+1+0'"
);

/// A match permitting the original challenge to continue without a new order.
const MATCH: &str = concat!(
    "HIRMS:3:2:3+0025::Match+3091::No confirmation needed'",
    "HIVPP:4:1:3+@1@x+++++DE79000000000000000002::::RCVC'",
    "HIRMS:5:2:4+3955::Approve in app'HITAN:6:7:5+4++ref+Check amount'"
);

/// Requires a new approval for the identical payment after explicit review.
const REVIEW: &str = concat!(
    "HIRMS:3:2:3+3090::Review'",
    "HIVPP:4:1:3+@1@x+++++DE79000000000000000002::::RCVC+Notice'",
    "HIRMS:5:2:5+3945::Invalidated'"
);

/// Rejects any unexpected payment or verification request.
struct Bank {
    /// Number of messages sent by the client.
    sent: AtomicUsize,
    /// Original order for comparison with the reviewed submission.
    payment: OnceLock<Vec<u8>>,
    /// Verification and authorization feedback.
    initial: String,
    /// Terminal business feedback.
    last: &'static str,
}

impl Transport for Bank {
    type Error = Infallible;
    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.sent.fetch_add(1, Ordering::Relaxed) + 1;
        let outer = parse_message(wire).expect("message");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("signed payload");
        let jobs = &inner[1..inner.len() - 1];
        let rows = match (n, jobs) {
            (1, [spa]) if spa.seg_type() == "HKSPA" => {
                "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE09000000000000000001:TESTDEFFXXX:123::280:10020030'"
            }
            (2, [check, payment, tan]) => {
                assert_eq!(
                    (check.seg_type(), payment.seg_type(), tan.seg_type()),
                    ("HKVPP", "HKCCS", "HKTAN")
                );
                assert_eq!(tan.de(1, 0), Some(b"HKCCS".as_slice()));
                let xml =
                    std::str::from_utf8(payment.de(2, 0).expect("payment document")).expect("XML");
                assert!(xml.contains("<InstdAmt Ccy=\"EUR\">0.01</InstdAmt>"));
                assert!(xml.contains("<IBAN>DE79000000000000000002</IBAN>"));
                self.payment
                    .set(xml.as_bytes().to_vec())
                    .expect("first payment");
                &self.initial
            }
            (3, [confirm, payment, tan]) if self.initial == REVIEW => {
                assert_eq!(
                    (confirm.seg_type(), payment.seg_type(), tan.seg_type()),
                    ("HKVPA", "HKCCS", "HKTAN")
                );
                assert!(confirm.is_binary(0, 0));
                assert_eq!(confirm.de(0, 0), Some(b"x".as_slice()));
                assert_eq!(payment.de(2, 0), self.payment.get().map(Vec::as_slice));
                assert_eq!(tan.de(1, 0), Some(b"HKCCS".as_slice()));
                "HIRMS:3:2:3+0020::Confirmed'HIRMS:4:2:4+3955::Approve in app'HITAN:5:7:5+4++ref+Check amount'"
            }
            (3 | 4, [tan]) if tan.seg_type() == "HKTAN" => {
                assert_eq!(tan.de(0, 0), Some(b"S".as_slice()));
                self.last
            }
            _ => panic!("unexpected order or replay"),
        };
        let body = format!("HIRMG:2:2+0010::OK'{rows}");
        let end = parse_message(body.as_bytes()).expect("bank reply").len() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:2+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{end}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Installs a synthetic login snapshot without prompting for a device.
fn ready(initial: String, last: &'static str) -> Client<Bank> {
    let mut client = Client::new(
        Bank {
            sent: AtomicUsize::new(0),
            payment: OnceLock::new(),
            initial,
            last,
        },
        DialogConfig {
            user_id: "12345".into(),
            bank_code: "10020030".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    client
        .set_authorization(Authorization::two_step(900).expect("function"))
        .expect("new client");
    client.capabilities =
        Capabilities::from_init(&parse_message(PARAMETERS.as_bytes()).expect("parameters"))
            .expect("capabilities");
    client
        .auth
        .ingest(&client.capabilities)
        .expect("permitted method");
    client.activate();
    client
}

/// No approval until the payee matches, no success without an order receipt.
#[tokio::test]
async fn verified_payment() {
    let to = "DE79000000000000000002".parse().expect("test IBAN");
    let payment = || EuroTransfer::new(&to, "Receiver", 1, None).expect("one cent");
    for (last, accepted) in [
        ("HIRMS:3:2:4+0020::Executed'HITAN:4:7:3+S++ref'", true),
        ("HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+S++ref'", true),
        ("HIRMS:3:2:3+0010::Status only'HITAN:4:7:3+S++ref'", false),
        (
            "HIRMS:3:2:3+0900::Approval valid'HITAN:4:7:3+S++ref'",
            false,
        ),
        ("HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+S++other'", false),
        (
            "HIRMS:3:2:3+0020::Executed'HIRMS:4:2:4+3040::Partial'HITAN:5:7:3+S++ref'",
            false,
        ),
    ] {
        let mut client = ready(MATCH.into(), last);
        let id = *client.accounts().next().expect("account").0;
        let Step::ConfirmOnDevice(approval) = client
            .send_euro_transfer(&id, payment())
            .start()
            .await
            .expect("initial check")
        else {
            panic!("missing challenge");
        };
        assert_eq!(
            matches!(approval.poll().await, Ok(Step::Complete(_))),
            accepted
        );
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 3);
    }
    for invalid in [
        // An initial exemption is not the final answer to a continuation.
        MATCH.replace(
            "HIRMS:5:2:4+3955::Approve in app'HITAN:6:7:5+4++ref+Check amount'",
            "HIRMS:5:2:5+3076::Exempt+0020::OK'HITAN:6:7:5+4++noref+nochallenge'",
        ),
        MATCH.replace("RCVC", "RVNM"),
        MATCH.replace("3091", "3090"),
        MATCH.replace("HIVPP:4:1:3", "HIVPP:4:1:4"),
        MATCH.replace("3091", "0020"),
        MATCH.replace("3955", "3945"),
        REVIEW.replace("RCVC", "RVNM"),
        REVIEW.replace(":2:5+3945", ":2:4+3945"),
        REVIEW.replace("3945::Invalidated", "3945::Invalidated+0020::Conflicting"),
        REVIEW.replace("3090::Review", "3090::Review+3091::Unneeded"),
    ] {
        let mut client = ready(invalid, "");
        let id = *client.accounts().next().expect("account").0;
        assert!(
            client
                .send_euro_transfer(&id, payment())
                .start()
                .await
                .is_err()
        );
        assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 2);
    }
}

/// A new authorization is legal only for the reviewed, frozen submission.
#[tokio::test]
async fn exact_match_with_invalidated_challenge() {
    for approve in [false, true] {
        // After HKVPA:3 + HKCCS:4 + HKTAN:5 the poll contains only HKTAN:3.
        let mut client = ready(
            REVIEW.into(),
            "HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+S++ref'",
        );
        let id = *client.accounts().next().expect("account").0;
        let to = "DE79000000000000000002".parse().expect("test IBAN");
        let payment = EuroTransfer::new(&to, "Receiver", 1, None).expect("one cent");
        let Outcome::Review(review) = client
            .send_euro_transfer(&id, payment)
            .await
            .expect("match")
        else {
            panic!("expected review");
        };
        assert_eq!(review.disclosure(), Some("Notice"));
        if approve {
            let Step::ConfirmOnDevice(step) = review
                .confirm_after_review()
                .start()
                .await
                .expect("confirmation")
            else {
                panic!("expected fresh approval");
            };
            let Step::Complete(receipt) = step.poll().await.expect("payment acknowledgment") else {
                panic!("expected a terminal receipt");
            };
            assert_eq!(receipt.feedback.len(), 1);
            assert_eq!(receipt.feedback[0].message.code(), "0020");
            assert!(client.ensure_active().is_ok());
            assert_eq!(client.transport.sent.load(Ordering::Relaxed), 4);
        } else {
            drop(review);
            assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
            assert_eq!(client.transport.sent.load(Ordering::Relaxed), 2);
        }
    }
}
