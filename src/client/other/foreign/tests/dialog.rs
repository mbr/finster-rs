//! Scripted PIN/TAN peer for the legacy and AZV payment paths.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::transfer;
use crate::{
    client::{Client, payments::transfers::document::TransferDocument},
    dialog::DialogConfig,
    parse_message,
    segments::hk::{Hkaom2, Hkaup1},
    transport::Transport,
};

/// Returns a length-delimited bank response for this dialog and message.
fn reply(n: usize, inner: &str) -> Vec<u8> {
    let trailer = inner.matches('\'').count() + 2;
    let tail = format!(
        "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{inner}'HNHBS:{trailer}:1+{n}'",
        inner.len()
    );
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Confirms each authorized payment only once, without retry or paging.
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        let body = match n {
            1 => concat!(
                "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                "HIAOMS:4:2:4+1+1+0+J:056;35;35;35;35'HIPINS:5:1:4+1+1+0+:::::HKAOM:N:HKSPA:N:HKAUP:N'",
                "HIUPA:6:4:4+12345+4+0'HIUPD:7:6:4+123::280:10020030++12345+1+EUR+Holder++Giro++HKAOM:1+HKSPA:1+HKAUP:1'",
                "HISPAS:8:3:4+1+1+0+J:J:N:N:0'HIAUPS:9:1:4+1+1+0+2:J:N:12500,::N:::urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.09'"
            ),
            2 => {
                let outer = parse_message(bytes).expect("signed envelope");
                let inner =
                    parse_message(outer[2].de(0, 0).expect("container")).expect("signed payment");
                let [_, payment, _] = inner.as_slice() else {
                    panic!("expected exactly one job")
                };
                let payment = payment.decode_as::<Hkaom2>().expect("negotiated HKAOM2");
                assert_eq!(payment.kontoverbindung_auftraggeber.number, "123");
                assert_eq!(
                    payment.iban_empfaenger.expect("payee IBAN"),
                    transfer().iban
                );
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Accepted+3710::Reporting notice'"
            }
            3 => {
                let outer = parse_message(bytes).expect("signed envelope");
                let inner =
                    parse_message(outer[2].de(0, 0).expect("container")).expect("signed inquiry");
                assert_eq!(inner[1].seg_type(), "HKSPA");
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE89370400440532013000:TESTDEFFXXX:123::280:10020030'"
            }
            4 => {
                let outer = parse_message(bytes).expect("signed envelope");
                let inner =
                    parse_message(outer[2].de(0, 0).expect("container")).expect("signed batch");
                let batch = inner[1].decode_as::<Hkaup1>().expect("negotiated HKAUP1");
                assert_eq!(batch.azv_pain_message, include_bytes!("../pain/batch.xml"));
                assert_eq!(
                    batch.summenfeld.expect("required sum").value.to_string(),
                    "30,35"
                );
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'"
            }
            _ => panic!("unexpected retransmission"),
        };
        Ok(reply(n, body))
    }
}

#[tokio::test]
async fn only_permitted_payment_is_sent_and_reporting_warning_survives() {
    let mut client = Client::new(
        Peer(AtomicUsize::new(0)),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("test login"),
        crate::client::login::LoginStep::Ready(_)
    ));
    let id = *client.accounts().next().expect("test account").0;
    let mut invalid = transfer();
    invalid.amount.value = "12500,01".parse().expect("amount");
    assert!(
        client
            .send_foreign_transfer_without_report(&id, invalid)
            .await
            .is_err()
    );
    assert!(
        client
            .send_foreign_transfer_without_report(&id, transfer())
            .await
            .expect("bank receipt")
            .reporting_notice
    );
    let document = TransferDocument::new(
        "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09",
        include_bytes!("../pain/batch.xml"),
    )
    .expect("fixture document");
    let receipt = client
        .send_international_transfer(&id, document)
        .await
        .expect("batch receipt");
    assert!(!receipt.reporting_notice);
    assert_eq!(client.transport.0.load(Ordering::Relaxed), 4);
}
