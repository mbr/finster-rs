//! Scripted exchanges for quotation selection and single-use submission.

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::{
    OrderStatus, Pending,
    model::{Maturity, Opening},
};
use crate::{
    client::{Client, Error},
    dialog::DialogConfig,
    field::Amount,
    parse_message,
    segments::hk::{Hkfgk3, Hkfgn4},
    transport::Transport,
};

/// Returns differently versioned quotations before accepting an opening.
#[derive(Default)]
struct Peer {
    /// Number of messages received, including login.
    exchanges: AtomicUsize,
    /// Simulates a lost acknowledgement after delivery.
    lose_reply: bool,
}

impl Transport for Peer {
    type Error = io::Error;
    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.exchanges.fetch_add(1, Ordering::Relaxed) + 1;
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
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:part?:2'HIFGK:4:3:3+V1:20260310:120000+20260401:20261001:1,5:A:1500,:EUR'"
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
                assert_eq!(open.anlagebetrag.value.to_string(), "1000,");
                assert_eq!(open.anlagebetrag.currency.as_str(), "EUR");
                assert!(open.eigene_rechnung);
                assert_eq!(open.wiederanlagekennzeichen.as_str(), "1");
                if self.lose_reply {
                    return Err(io::Error::other("connection lost after delivery"));
                }
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIFGN:4:4:3+7654321::280:10020030+R42'"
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

/// Logs in to a fresh scripted dialog.
async fn client() -> Client<Peer> {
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
        crate::client::login::LoginStep::Ready(_)
    ));
    client
}

/// Requests an opening with a principal below the first tier's minimum.
async fn pending(client: &mut Client<Peer>) -> Pending<'_, Peer> {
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
    client
        .open_term_deposit(&debit, instructions)
        .await
        .expect("current offers")
}

/// Submits the reviewed tier with its quotation version and original funding.
#[tokio::test]
async fn selects_current_offer_across_pages() {
    let mut client = client().await;
    let opening = pending(&mut client).await;
    let offers = opening.offers();
    assert_eq!(offers.len(), 2);
    assert_eq!(offers[0].version().konditionenversion, "V1");
    assert_eq!(offers[1].version().konditionenversion, "V2");
    assert_eq!(offers[1].terms().zinssatz.to_string(), "2,5");
    let confirmation = opening.select(1).await.expect("confirmed opening");
    assert_eq!(confirmation.status, OrderStatus::Executed);
    assert_eq!(confirmation.account.expect("account").number, "7654321");
    assert_eq!(confirmation.reference.as_deref(), Some("R42"));
}

/// Neither dropping nor leaking a selection unlocks the client or sends an order.
#[tokio::test]
async fn abandoned_selection_keeps_the_dialog_poisoned() {
    for case in 0..3 {
        let mut client = client().await;
        let opening = pending(&mut client).await;
        let currency = opening.offers()[1].currency();
        match case {
            0 => drop(opening),
            1 => drop(opening.select(1)),
            _ => std::mem::forget(opening),
        }
        assert!(matches!(
            client.term_deposit_terms(currency).await,
            Err(Error::Poisoned)
        ));
        assert_eq!(client.transport.exchanges.load(Ordering::Relaxed), 3);
    }
}

/// Rejects both out-of-range indices and unsuitable tiers before transmission.
#[tokio::test]
async fn invalid_selection_sends_no_order() {
    for (index, reason) in [
        (2, "no current deposit tier selected"),
        (0, "deposit amount outside quoted tier"),
    ] {
        let mut client = client().await;
        let result = pending(&mut client).await.select(index).await;
        assert!(matches!(result, Err(Error::Protocol(message)) if message == reason));
        assert_eq!(client.transport.exchanges.load(Ordering::Relaxed), 3);
        assert!(matches!(client.ensure_active(), Err(Error::Poisoned)));
    }
}

/// Never retries a mutation whose reply is lost.
#[tokio::test]
async fn never_resends_on_lost_reply() {
    let mut client = client().await;
    client.transport.lose_reply = true;
    let opening = pending(&mut client).await;
    let currency = opening.offers()[1].currency();
    assert!(matches!(opening.select(1).await, Err(Error::Transport(_))));
    assert_eq!(client.transport.exchanges.load(Ordering::Relaxed), 4);
    assert!(matches!(
        client.term_deposit_terms(currency).await,
        Err(Error::Poisoned)
    ));
}
