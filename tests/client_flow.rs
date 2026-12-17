//! Exercises the public client across a complete synthetic PIN/TAN dialog.

#[path = "client_flow/auto_method.rs"]
mod auto_method;
#[path = "client_flow/named_medium.rs"]
mod named_medium;
#[path = "client_flow/peer.rs"]
mod peer;

use std::{env, io, process::Command, sync::Arc};

use base64::{Engine, engine::general_purpose::STANDARD};
use finster::{
    client::{Client, Error, capabilities::Capabilities, login::LoginStep},
    dialog::DialogConfig,
};
use peer::Peer;
use sec::Secret;
use tracing_subscriber::EnvFilter;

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

/// Checks the disclosure boundary on a synthetic exchange. Isolated processes
/// let each case set its own raw opt-in without mutating the test runner's env.
#[tokio::test]
async fn trace_disclosure_boundary() {
    const CHILD: &str = "FINSTER_TEST_TRACE_CHILD";
    if env::var_os(CHILD).is_some() {
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env())
            .with_writer(io::stderr)
            .with_ansi(false)
            .init();
        let (mut client, caps, _) = login("1234567").await;
        let mut accounts = caps.accounts();
        let (current, _) = accounts.next().expect("current account");
        let (restricted, _) = accounts.next().expect("restricted account");
        assert!(matches!(
            client.balance(restricted).await,
            Err(Error::NotAllowed { .. })
        ));
        client.balance(current).await.expect("permitted balance");
        client.close().await.expect("orderly close");
        return;
    }

    for (level, raw, exposed) in [
        ("info", Some("1"), false),
        ("debug", Some("1"), false),
        ("trace", None, false),
        ("trace", Some("true"), false),
        ("trace", Some("1"), true),
    ] {
        let mut command = Command::new(env::current_exe().expect("test executable"));
        command
            .args(["--exact", "trace_disclosure_boundary", "--nocapture"])
            .env(CHILD, "1")
            .env("RUST_LOG", format!("finster={level}"))
            .env_remove("FINSTER_TRACE_RAW");
        if let Some(raw) = raw {
            command.env("FINSTER_TRACE_RAW", raw);
        }
        let output = command.output().expect("run synthetic dialog");
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{log}");
        assert_eq!(
            log.lines().filter(|l| l.contains(" INFO ")).count(),
            2,
            "{log}"
        );
        let warnings: Vec<_> = log
            .lines()
            .filter(|l| l.contains(" WARN ") && l.contains("FinTS 4"))
            .collect();
        assert_eq!(warnings.len(), 1, "{log}");
        assert!(warnings[0].contains("1040"));
        assert!(!log.contains("Neue BPD"));
        assert_eq!(log.contains(" DEBUG "), level != "info", "{log}");
        let packets: Vec<_> = log
            .split_whitespace()
            .filter_map(|field| field.strip_prefix("wire_base64="))
            .map(|payload| {
                STANDARD
                    .decode(payload.trim_matches('"'))
                    .expect("base64 wire trace")
            })
            .collect();
        assert_eq!(packets.len(), if exposed { 6 } else { 0 }, "{log}");
        for marker in [
            "synthetic-pin-canary",
            "10020030",
            "Giro Spezial",
            "Nachricht entgegengenommen",
        ] {
            assert!(!log.contains(marker), "{level} / {raw:?}: {log}");
            assert_eq!(
                packets
                    .iter()
                    .any(|packet| packet.windows(marker.len()).any(|w| w == marker.as_bytes())),
                exposed
            );
        }
    }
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
