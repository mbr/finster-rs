//! Wire examples of indicative quotes and a version-bound pickup order.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::{CashProduct, pickup_order, rate_request, terms_request};
use crate::{
    client::Client,
    dialog::DialogConfig,
    field::{Amount, BankId, CountryCode, NationalAccount},
    segments::{SegmentPayload, hi},
    transport::Transport,
    wire::{parse_message, writer::MessageWriter},
};

/// Expects exactly two rate pages, a fresh terms query and one order.
#[derive(Default)]
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = 1 + self.0.fetch_add(1, Ordering::SeqCst);
        let outer = parse_message(bytes).expect("signed envelope");
        let inner = outer[2].de(0, 0).expect("signed content");
        let (expected, body) = match n {
            1 => (
                "HKIDN:",
                concat!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIDVKS:4:2:4+1+1+0+N:J'HISRKS:5:2:4+1+1+0+N:J:1'HISRBS:6:2:4+1+1+0+N:0:0:J'",
                    "HIPINS:7:1:4+1+1+0+:::::HKDVK:N:HKSRK:N:HKSRB:N'HIUPA:8:4:4+12345+4+1'",
                    "HIUPD:9:6:4+123::280:10020030++12345+1+EUR+Holder++++HKSRB:1'"
                ),
            ),
            2 => (
                "HKDVK:3:2++EUR'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:cursor'HIDVK:4:2:3+JPY++100+1++1,2:::20250101'",
            ),
            3 => (
                "HKDVK:3:2++EUR++cursor'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIDVK:4:2:3+USD++1+1++1,2:::20250101'",
            ),
            4 => (
                "HKSRK:3:2+1+USD+EUR'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HISRK:4:2:3+1+USD++1+1++1,2:::20250101+1+50,:USD+10,:USD+++++++3+A1:2:1'",
            ),
            5 => (
                "HKSRB:3:2+123::280:10020030+1+A1+++++60,:USD:3'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Reserved'",
            ),
            _ => panic!("unexpected exchange {n}"),
        };
        assert!(
            inner
                .windows(expected.len())
                .any(|w| w == expected.as_bytes()),
            "unexpected request {n}"
        );
        let trailer = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

#[tokio::test]
async fn quoted_branch_order_uses_negotiated_account_after_paged_rates() {
    let mut client = Client::new(
        Peer::default(),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("init"),
        crate::client::login::LoginStep::Ready(_)
    ));
    let euro = "EUR".parse().expect("currency");
    assert!(
        client
            .cash_order_terms(CashProduct::TravellersCheques, euro, None)
            .await
            .is_err()
    );
    let rates = client
        .exchange_rates(euro, None)
        .await
        .expect("paged rates");
    assert_eq!(
        rates
            .iter()
            .map(|r| r.fremdwaehrung.as_str())
            .collect::<Vec<_>>(),
        ["JPY", "USD"]
    );
    let account = *client.capabilities().accounts().next().expect("account").0;
    client
        .order_cash_or_travellers_cheques(
            &account,
            CashProduct::Cash,
            Amount {
                value: "60,".parse().expect("amount"),
                currency: "USD".parse().expect("currency"),
            },
            "A1",
        )
        .await
        .expect("accepted for pickup");
}

/// Encodes the single customer job without a security envelope.
fn wire<P: SegmentPayload>(payload: &P) -> Vec<u8> {
    let mut bytes = vec![];
    MessageWriter::new(&mut bytes)
        .write_payload(3, None, payload)
        .expect("valid request");
    bytes
}

#[test]
fn paged_quote_requests_preserve_filter_and_opaque_cursor() {
    let euro = "EUR".parse().expect("currency");
    let usd = "USD".parse().expect("currency");
    assert_eq!(wire(&rate_request(euro, None, None)), b"HKDVK:3:2++EUR'");
    assert_eq!(
        wire(&terms_request(
            CashProduct::JointTravellersCheques,
            euro,
            Some(usd),
            Some("+v2".into())
        )),
        b"HKSRK:3:2+3+USD+EUR++?+v2'"
    );
    let response = parse_message(b"HIDVK:6:2:3+USD++1+1++1,2:::20250101'").expect("bank reply");
    let rate = response[0].decode_as::<hi::Hidvk2>().expect("quote");
    assert_eq!(rate.briefkurs.kurs.to_string(), "1,2");
    assert_eq!(rate.fremdwaehrung, usd);
}

#[test]
fn pickup_requires_matching_version_and_integral_lots_above_minimum() {
    let response =
        parse_message(b"HISRK:5:2:3+1+USD++1+1++1,2:::20250101+1+50,:USD+10,:USD+++++++3+A1:2:1'")
            .expect("bank reply");
    let terms = response[0].decode_as::<hi::Hisrk2>().expect("pickup terms");
    let build = |value: &str, version: &str| {
        pickup_order(
            NationalAccount {
                number: "123".into(),
                subaccount: None,
                bank: BankId {
                    country: CountryCode::GERMANY,
                    code: Some("12345678".into()),
                },
            },
            CashProduct::Cash,
            Amount {
                value: value.parse().expect("amount"),
                currency: "USD".parse().expect("currency"),
            },
            version,
            &terms,
        )
    };
    assert!(build("40,", "A1").is_none());
    assert!(build("55,", "A1").is_none());
    assert!(build("60,", "A0").is_none());
    assert_eq!(
        wire(&build("60,", "A1").expect("quoted pickup")),
        b"HKSRB:3:2+123::280:12345678+1+A1+++++60,:USD:3'"
    );
}
