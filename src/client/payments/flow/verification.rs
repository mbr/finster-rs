//! Exercises verified single transfers, including continuation references.

use std::{
    convert::Infallible,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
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
    /// Negotiated instant version and whether the bank offers conversion.
    instant: Option<(u16, bool)>,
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
        if let [_, payment, tan] = jobs {
            let job = if let Some((version, conversion)) = self.instant {
                assert_eq!(payment.version(), version);
                assert_eq!(payment.de(3, 0), conversion.then_some(b"N".as_slice()));
                "HKIPZ"
            } else {
                "HKCCS"
            };
            assert_eq!(payment.seg_type(), job);
            assert_eq!(tan.seg_type(), "HKTAN");
            assert_eq!(tan.de(1, 0), Some(job.as_bytes()));
        }
        let rows = match (n, jobs) {
            (1 | 5, [spa]) if spa.seg_type() == "HKSPA" => {
                "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE09000000000000000001:TESTDEFFXXX:123::280:10020030'"
            }
            (2, [check, payment, _]) => {
                assert_eq!(check.seg_type(), "HKVPP");
                let xml =
                    std::str::from_utf8(payment.de(2, 0).expect("payment document")).expect("XML");
                assert_eq!(
                    xml.contains("<LclInstrm><Cd>INST</Cd></LclInstrm>"),
                    self.instant.is_some()
                );
                if self.instant.is_some() {
                    assert!(xml.contains("pain.001.001.03"));
                }
                assert!(xml.contains("<InstdAmt Ccy=\"EUR\">0.01</InstdAmt>"));
                assert!(xml.contains("<IBAN>DE79000000000000000002</IBAN>"));
                self.payment
                    .set(xml.as_bytes().to_vec())
                    .expect("first payment");
                &self.initial
            }
            (3, [confirm, payment, _]) if self.initial == REVIEW => {
                assert_eq!(confirm.seg_type(), "HKVPA");
                assert!(confirm.is_binary(0, 0));
                assert_eq!(confirm.de(0, 0), Some(b"x".as_slice()));
                assert_eq!(payment.de(2, 0), self.payment.get().map(Vec::as_slice));
                "HIRMS:3:2:3+0020::Confirmed'HIRMS:4:2:4+3955::Approve in app'HITAN:5:7:5+4++ref+Check amount'"
            }
            (3 | 4, [tan]) if tan.seg_type() == "HKTAN" => {
                assert_eq!(tan.de(0, 0), Some(b"S".as_slice()));
                self.last
            }
            (6, [query]) if query.seg_type() == "HKIPS" => {
                assert_eq!(query.de(2, 0), Some(b"ID".as_slice()));
                "HIRMS:3:2:3+0020::OK'HIIPS:4:1:3+DE09000000000000000001:TESTDEFFXXX+++ID++7'"
            }
            _ => panic!("unexpected order or replay"),
        };
        let summary = if rows.contains("3982::") || rows.contains("3070::") {
            "3060::Warnings"
        } else {
            "0010::OK"
        };
        let body = format!("HIRMG:2:2+{summary}'{rows}");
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
            instant: None,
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

/// Overrides the general pain format and advertises only instant payments.
fn instant(version: u16, conversion: bool, last: &'static str) -> Client<Bank> {
    let mut client = ready(REVIEW.into(), last);
    client.transport.instant = Some((version, conversion));
    let field = match (version, conversion) {
        (1, _) => "",
        (_, true) => "J:",
        (_, false) => "N:",
    };
    let payment = format!(
        "HIIPZS:4:{version}:4+1+1+1+{field}ABCD:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.03'"
    );
    let bpd = PARAMETERS
        .replace("HKCCS", "HKIPZ")
        .replace("HICCSS:4:1:4+1+1+1'", &payment)
        .replace("HKSPA:N", "HKIPS:N:HKSPA:N")
        .replace("HKSPA:1'", "HKSPA:1+HKIPS:1'HIIPSS:13:1:4+1+1+1+0'");
    client.capabilities =
        Capabilities::from_init(&parse_message(bpd.as_bytes()).expect("parameters"))
            .expect("capabilities");
    client
}

/// The verified order retains the instant instrument and refuses conversion.
#[tokio::test]
async fn instant_payment_after_review() {
    for (version, conversion, last, expected) in [
        (
            1,
            false,
            "HIRMS:3:2:4+0020::OK'HIIPZ:4:1:4+ID++7'HITAN:5:7:3+S++ref'",
            "7",
        ),
        (
            2,
            false,
            "HIRMS:3:2:3+0020::OK+3070::Processing:abc?:1'HIIPZ:4:2:3+ID++7'HITAN:5:7:3+S++ref+Check amount'",
            "7",
        ),
        (
            2,
            true,
            "HIRMS:3:2:3+3045::Check'HIIPZ:4:2:3+ID++3'HITAN:5:7:3+S++ref'",
            "3",
        ),
        (
            2,
            false,
            "HIRMS:3:2:3+3045::Check+3982::Status delayed+3982::Check account'HIIPZ:4:2:3+ID++3'HITAN:5:7:3+S++ref'",
            "3",
        ),
        (
            1,
            false,
            "HIRMS:3:2:4+3982::Status delayed+3045::Check+3982::Check account'HIIPZ:4:1:4+ID++3'HITAN:5:7:3+S++ref'",
            "3",
        ),
    ] {
        let mut client = instant(version, conversion, last);
        let id = *client.accounts().next().expect("account").0;
        let to = "DE79000000000000000002".parse().expect("test IBAN");
        let payment = EuroTransfer::new(&to, "Receiver", 1, None)
            .expect("one cent")
            .instant();
        let Outcome::Review(review) = client
            .send_euro_transfer(&id, payment)
            .await
            .expect("match")
        else {
            panic!("expected review")
        };
        let Step::ConfirmOnDevice(step) = review
            .confirm_after_review()
            .start()
            .await
            .expect("challenge")
        else {
            panic!("expected approval")
        };
        let Step::Complete(receipt) = step.poll().await.expect("receipt") else {
            panic!("expected final feedback")
        };
        assert_eq!(receipt.orders[0].status.as_deref(), Some(expected));
        if last.contains("3070") {
            assert_eq!(receipt.feedback[1].message.code(), "3070");
            assert_eq!(receipt.feedback[1].parameters, ["abc:1"]);
        }
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 4);
        if expected == "3" {
            if last.contains("3982") {
                let notices: Vec<_> = receipt
                    .feedback
                    .iter()
                    .filter(|c| c.message.code() == "3982")
                    .map(|c| c.message.text())
                    .collect();
                assert_eq!(notices, [Some("Status delayed"), Some("Check account")]);
            }
            assert!(
                client
                    .instant_transfer_status_delay()
                    .expect("minimum delay")
                    .is_zero()
            );
            let order = receipt.orders[0].order_id.as_deref().expect("bank ID");
            let status = client
                .instant_transfer_status(&id, order, Instant::now())
                .await
                .expect("status inquiry");
            assert_eq!(
                status
                    .details
                    .expect("one result")
                    .status_sepaauftrag
                    .as_deref(),
                Some("7")
            );
            assert_eq!(client.transport.sent.load(Ordering::Relaxed), 6);
        }
    }
}

/// Bank explanations remain accessible without logging text or parameters.
#[tokio::test]
async fn rejected_approval_preserves_only_the_explanation() {
    let mut client = instant(
        1,
        false,
        "HIRMS:3:2:3+9050::Summary+9210::Private reason:parameter'",
    );
    let id = *client.accounts().next().expect("account").0;
    let to = "DE79000000000000000002".parse().expect("test IBAN");
    let payment = EuroTransfer::new(&to, "Receiver", 1, None)
        .expect("one cent")
        .instant();
    let Outcome::Review(review) = client
        .send_euro_transfer(&id, payment)
        .await
        .expect("match")
    else {
        panic!("expected review")
    };
    let Step::ConfirmOnDevice(step) = review
        .confirm_after_review()
        .start()
        .await
        .expect("challenge")
    else {
        panic!("expected approval")
    };
    let Err(error) = step.poll().await else {
        panic!("expected rejection")
    };
    let display = format!("{error} {error:?}");
    assert!(!display.contains("Private") && !display.contains("parameter"));
    let Error::BankRejected {
        codes,
        explanations,
    } = error
    else {
        panic!("expected bank rejection")
    };
    assert!(codes.iter().any(|c| c == "9210"));
    assert_eq!(explanations.len(), 1);
    assert_eq!(explanations[0].text(), Some("Private reason"));
    assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 4);
}

/// A failed poll, a conversion or conflicting references never trigger a retry.
#[tokio::test]
async fn instant_failures_stop_the_dialog() {
    for last in [
        "HIRMS:3:2:3+9210::Rejected'",
        "HIRMS:3:2:3+0020::OK+3270::Converted'HITAN:4:7:3+S++ref'",
        "HIRMS:3:2:3+0020::OK'HIIPZ:4:1:3+ID++7'HIIPZ:5:1:4+OTHER++6'HITAN:6:7:3+S++ref'",
        "HIRMS:3:2:3+3956::Pending+3045::Check'HITAN:4:7:3+S++ref'",
        "HIRMS:3:2:3+0020::OK+3982::Advice'HIIPZ:4:1:3+ID++7'HITAN:5:7:3+S++ref'",
        "HIRMS:3:2:3+3046::Check history+3982::Advice'HITAN:4:7:3+S++ref'",
        "HIRMS:3:2:3+3045::Check+3982::Advice'HITAN:4:7:3+S++ref'",
        "HIRMS:3:2:3+3045::Check+3982::Advice'HIIPZ:4:1:3+ID++3'HIIPZ:5:1:3+OTHER++3'HITAN:6:7:3+S++ref'",
        "HIRMS:3:2:3+3045::Check'HIRMS:4:2:4+3982::Advice'HIIPZ:5:1:3+ID++3'HITAN:6:7:3+S++ref'",
        "HIRMS:3:2:4+3045::Check'HIRMS:4:2:3+3982::Advice'HIIPZ:5:1:4+ID++3'HITAN:6:7:3+S++ref'",
        "HIRMS:3:2:3+3045::Check+3982::Advice+3956::Pending'HIIPZ:4:1:3+ID++3'HITAN:5:7:3+S++ref'",
        "HIRMS:3:2:3+3045::Check+3982::Advice+3270::Converted'HIIPZ:4:1:3+ID++3'HITAN:5:7:3+S++ref'",
        "HIRMS:3:2:3+3045::Check+3982::Advice'HIIPZ:4:1:3+ID++3'HITAN:5:7:3+S++other'",
    ] {
        let mut client = instant(1, false, last);
        let id = *client.accounts().next().expect("account").0;
        let to = "DE79000000000000000002".parse().expect("test IBAN");
        let payment = EuroTransfer::new(&to, "Receiver", 1, None)
            .expect("one cent")
            .instant();
        let Outcome::Review(review) = client
            .send_euro_transfer(&id, payment)
            .await
            .expect("match")
        else {
            panic!("expected review")
        };
        let Step::ConfirmOnDevice(step) = review
            .confirm_after_review()
            .start()
            .await
            .expect("challenge")
        else {
            panic!("expected approval")
        };
        assert!(step.poll().await.is_err());
        assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
        assert_eq!(client.transport.sent.load(Ordering::Relaxed), 4);
    }
}

/// Unsupported instant payment must not fall through to permitted HKCCS.
#[tokio::test]
async fn no_implicit_conversion() {
    let mut client = ready(MATCH.into(), "");
    let id = *client.accounts().next().expect("account").0;
    let to = "DE79000000000000000002".parse().expect("test IBAN");
    let payment = EuroTransfer::new(&to, "Receiver", 1, None)
        .expect("one cent")
        .instant();
    assert!(client.send_euro_transfer(&id, payment).await.is_err());
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 0);
}

/// No approval until the payee matches, no success without an order receipt.
#[tokio::test]
async fn verified_payment() {
    let to = "DE79000000000000000002".parse().expect("test IBAN");
    let payment = || EuroTransfer::new(&to, "Receiver", 1, None).expect("one cent");
    for (last, accepted) in [
        ("HIRMS:3:2:4+0020::Executed'HITAN:4:7:3+S++ref'", true),
        ("HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+S++ref'", true),
        (
            "HIRMS:3:2:3+0020::Executed+3070::Processing:id'HITAN:4:7:3+S++ref+Check amount'",
            true,
        ),
        (
            "HIRMS:3:2:4+0010::Received+3070::Processing:id'HITAN:4:7:3+S++ref'",
            true,
        ),
        ("HIRMS:3:2:3+0010::Status only'HITAN:4:7:3+S++ref'", false),
        (
            "HIRMS:3:2:3+0900::Approval valid'HITAN:4:7:3+S++ref'",
            false,
        ),
        ("HIRMS:3:2:3+0020::Executed'HITAN:4:7:3+S++other'", false),
        (
            "HIRMS:3:2:3+3045::Check+3982::Advice'HITAN:4:7:3+S++ref'",
            false,
        ),
        (
            "HIRMS:3:2:3+0020::Executed'HIRMS:4:2:4+3040::Partial:cursor'HITAN:5:7:3+S++ref'",
            false,
        ),
        (
            "HIRMS:3:2:4+0020::Executed'HIRMS:4:2:3+3040::Partial:cursor'HITAN:5:7:3+S++ref'",
            false,
        ),
        (
            "HIRMS:3:2:4+0010::Received+0020::Executed'HITAN:4:7:3+S++ref'",
            false,
        ),
        (
            "HIRMS:3:2:4+0020::Executed'HIRMS:4:2:3+3070::Processing:id'HITAN:5:7:3+S++ref'",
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
        match approval.poll().await {
            Ok(Step::Complete(Outcome::Accepted(receipt))) if accepted => {
                if last.contains("3070") {
                    assert_eq!(receipt.feedback[1].message.code(), "3070");
                    assert_eq!(receipt.feedback[1].parameters, ["id"]);
                }
            }
            Err(Error::Unconfirmed { codes }) if last.contains("3040") => {
                assert_eq!(codes, ["0010", "0020", "3040"]);
            }
            Err(_) if !accepted && !last.contains("3040") => (),
            _ => panic!("unexpected outcome for {last}"),
        }
        if !accepted {
            assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
        }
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
        format!("{REVIEW}HITAN:6:7:5+4++ref+nochallenge'"),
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
