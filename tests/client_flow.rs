//! Exercises the public client across a complete synthetic PIN/TAN dialog.

#[path = "client_flow/auto_method.rs"]
mod auto_method;
#[path = "client_flow/named_medium.rs"]
mod named_medium;
#[path = "client_flow/peer.rs"]
mod peer;

use std::sync::Arc;

use finster::{
    client::{Client, Error, capabilities::Capabilities, login::LoginStep},
    dialog::DialogConfig,
};
use peer::Peer;
use sec::Secret;

/// Opens a synthetic dialog whose peer will identify `account` in its report.
async fn login(account: &str) -> (Client<Peer>, Arc<Capabilities>, Peer) {
    let peer = Peer::reporting(account);
    let mut client = Client::new(
        peer.clone(),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("synthetic-pin-canary".into()),
            system_id: Some("2".into()),
        },
    );
    let LoginStep::Ready(caps) = client.login().await.expect("dialog initialized") else {
        panic!("expected login without a challenge")
    };
    (client, caps, peer)
}

/// The same dialog must keep its account permissions, negotiated job version,
/// dialog ID and sequence number through the final `HKEND` acknowledgement.
#[tokio::test]
async fn cached_accounts_govern_the_signed_balance_exchange() {
    let (mut client, caps, peer) = login("1234567").await;
    assert!(Arc::ptr_eq(&caps, client.capabilities()));
    assert_eq!((caps.bpd_version(), caps.upd_version()), (3, 4));
    let [(current, giro), (restricted, savings)] = caps.accounts().collect::<Vec<_>>()[..] else {
        panic!("expected both account records from the init reply")
    };
    assert_eq!(giro.product.as_deref(), Some("Giro Spezial"));
    assert_eq!(savings.product.as_deref(), Some("Sparen"));
    assert!(matches!(
        client.balance(restricted).await,
        Err(Error::NotAllowed { feedback }) if feedback.is_empty()
    ));
    assert_eq!(
        peer.count(),
        1,
        "preflight rejection must not send a request"
    );
    let balance = client.balance(current).await.expect("permitted balance");
    assert_eq!(balance.booked.to_string(), "-42.07 EUR");
    assert_eq!(
        balance.pending.expect("pending credit").to_string(),
        "1.23 EUR"
    );
    client.close().await.expect("orderly close");
    assert_eq!(peer.count(), 3);
}

/// Correct reference numbers and positive feedback cannot authorize attributing
/// another account's report to the account that was queried.
#[tokio::test]
async fn a_success_reply_for_another_account_is_not_a_balance() {
    let (mut client, caps, peer) = login("1234568").await;
    let (requested, _) = caps.accounts().next().expect("current account");
    assert!(matches!(
        client.balance(requested).await,
        Err(Error::Protocol(_))
    ));
    assert_eq!(peer.count(), 2);
}
