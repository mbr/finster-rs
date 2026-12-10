//! Scripted exchange for quotation paging and uncertain order delivery.

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::model::{Maturity, Opening};
use crate::{
    client::{Client, Error},
    dialog::DialogConfig,
    field::Amount,
    parse_message,
    segments::hk::{Hkfgk3, Hkfgn4},
    transport::Transport,
};

/// Returns differently versioned quotations and loses the opening acknowledgement.
#[derive(Default)]
struct Peer(AtomicUsize);

impl Transport for Peer {
    type Error = io::Error;
    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        let outer = parse_message(bytes).expect("signed envelope");
        let body = outer
            .iter()
            .find(|s| s.seg_type() == "HNVSD")
            .expect("container")
            .de(0, 0)
            .expect("payload");
        let request = parse_message(body).expect("signed request");
        let inner = match n {
            1 => concat!(
                "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                "HIFGKS:4:3:4+1+1+1+EUR'HIFGNS:5:4:4+1+1+1+N:N:N:1'",
                "HIPINS:6:1:4+1+1+0+:::::HKFGK:N:HKFGN:N'HIUPA:7:4:4+12345+4+1'",
                "HIUPD:8:6:4+1234567::280:10020030++12345+1+EUR+Holder++Current++HKFGN:1'"
            ),
            2 | 3 => {
                let q = request
                    .iter()
                    .find(|s| s.seg_type() == "HKFGK")
                    .expect("terms request")
                    .decode_as::<Hkfgk3>()
                    .expect("valid terms request");
                assert_eq!(q.waehrung_der_konditionen.as_str(), "EUR");
                assert_eq!(q.aufsetzpunkt.as_deref(), (n == 3).then_some("part:2"));
                if n == 2 {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:part?:2'HIFGK:4:3:3+V1:20260310:120000+20260401:20261001:1,5:A'"
                } else {
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIFGK:4:3:3+V2:20260311:120000+20260401:20261001:2,5:A'"
                }
            }
            4 => {
                let open = request
                    .iter()
                    .find(|s| s.seg_type() == "HKFGN")
                    .expect("opening")
                    .decode_as::<Hkfgn4>()
                    .expect("valid opening");
                assert_eq!(open.version_der_konditionen.konditionenversion, "V2");
                assert_eq!(open.festgeldkondition.zinssatz.to_string(), "2,5");
                assert_eq!(open.belastungskonto.number, "1234567");
                return Err(io::Error::other("connection lost after delivery"));
            }
            _ => panic!("unexpected replay"),
        };
        let trailer = inner.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{inner}'HNHBS:{trailer}:1+{n}'",
            inner.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Selects from all pages and never retries a mutation whose reply is lost.
#[tokio::test]
async fn selects_current_offer_and_never_resends_on_lost_reply() {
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
        client.login().await.expect("offline login"),
        crate::client::login::LoginStep::Ready
    ));
    let debit = *client.accounts().next().expect("funding account").0;
    let currency = "EUR".parse().expect("currency");
    let instructions = Opening {
        amount: Amount {
            value: "1000,".parse().expect("principal"),
            currency,
        },
        own_account: true,
        maturity: Maturity::PayOut,
        existing_account: None,
        reference: None,
        statements: None,
        payout: None,
        interest: None,
    };
    let result = client
        .open_term_deposit(&debit, instructions, |offers| {
            assert_eq!(offers.len(), 2);
            Some(1)
        })
        .await;
    assert!(matches!(result, Err(Error::Transport(_))));
    assert!(matches!(
        client.term_deposit_terms(currency).await,
        Err(Error::State)
    ));
}
