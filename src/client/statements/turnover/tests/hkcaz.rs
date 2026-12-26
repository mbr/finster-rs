//! Checks period turnover account selection on the signed wire.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::envelope;
use crate::{
    client::{
        Client, Error,
        statements::turnover::{TurnoverFormat, TurnoverPage, TurnoverReport},
    },
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// Domestic selector including the selected subaccount.
const NATIONAL: &str = "123:01:280:10020030";
/// Complete international selector.
const PAIR: &str = "DE00123:ABCDEF12";
/// Combined selector when national identifiers are permitted.
const BOTH: &str = "DE00123:ABCDEF12:123:01:280:10020030";

/// Supplies the UPD and discovery behavior for one synthetic dialog.
#[derive(Clone, Copy)]
enum Directory {
    /// Both international identifiers are in the UPD; discovery is unnecessary.
    Complete,
    /// The UPD does not list HKSPA.
    Unlisted,
    /// Negotiated `HKSPA` version and reply to the unfiltered account inquiry.
    Lookup(u16, &'static str),
}

/// Serves deterministic BPD, UPD and discovery rows without a network transport.
struct Bank {
    /// National-identifier flag in HISPAS.
    policy: char,
    /// Domestic selector in the UPD, possibly empty.
    national: &'static str,
    /// IBAN in the UPD, possibly empty.
    iban: &'static str,
    /// Source of international identifiers.
    directory: Directory,
    /// Exact permitted HKCAZ selector, or none if resolution must fail.
    expected: Option<&'static str>,
    /// Optional complete reply to the period inquiry.
    turnover_reply: Option<String>,
    /// Counts all requests including initialization.
    exchanges: AtomicUsize,
}

impl Transport for Bank {
    type Error = Infallible;

    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Infallible> {
        let n = self.exchanges.fetch_add(1, Ordering::Relaxed) + 1;
        let outer = parse_message(wire).expect("signed envelope");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("signed body");
        let data = match (self.directory, n) {
            (directory, 1) => {
                let (version, reserved) = match directory {
                    Directory::Lookup(2, _) => (2, ""),
                    _ => (3, ":0"),
                };
                let permission = if matches!(directory, Directory::Unlisted) {
                    ""
                } else {
                    "+HKSPA:1"
                };
                let extension = if matches!(directory, Directory::Complete) {
                    // The extension follows all 999 permission slots in HIUPD:6.
                    format!(r#"{}{{"Ver"?:"01.00","BIC"?:"ABCDEF12"}}"#, "+".repeat(998))
                } else {
                    String::new()
                };
                format!(
                    concat!(
                        "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                        "HICAZS:4:1:4+1+1+1+90:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08'",
                        "HISPAS:5:{}:4+1+1+1+N:{}:N:N{}'",
                        "HIPINS:6:1:4+1+1+0+:::::HKCAZ:N:HKSPA:N'HIUPA:7:4:4+12345+4+0'",
                        "HIUPD:8:6:4+{}+{}+12345+1+EUR+Holder++Giro++HKCAZ:1{}{}'"
                    ),
                    version, self.policy, reserved, self.national, self.iban, permission, extension
                )
            }
            (Directory::Lookup(version, reply), 2) => {
                let [_, order, _] = inner.as_slice() else {
                    panic!("expected one discovery order")
                };
                assert_eq!((order.seg_type(), order.version()), ("HKSPA", version));
                let accounts = match version {
                    2 => {
                        order
                            .decode_as::<crate::segments::hk::Hkspa2>()
                            .expect("discovery")
                            .kontoverbindung
                    }
                    _ => {
                        order
                            .decode_as::<crate::segments::hk::Hkspa3>()
                            .expect("discovery")
                            .kontoverbindung
                    }
                };
                assert!(accounts.is_empty());
                reply.into()
            }
            (Directory::Complete | Directory::Unlisted, 2) | (Directory::Lookup(..), 3) => {
                let expected = self
                    .expected
                    .expect("unexpected turnover after failed resolution");
                let [_, order, _] = inner.as_slice() else {
                    panic!("expected one turnover order")
                };
                assert_eq!((order.seg_type(), order.version()), ("HKCAZ", 1));
                assert_eq!(
                    order.deg(0).expect("account KTI"),
                    expected.split(':').map(str::as_bytes).collect::<Vec<_>>()
                );
                if let Some(reply) = &self.turnover_reply {
                    return Ok(envelope(n, reply));
                }
                format!(
                    "HIRMS:3:2:3+0020::OK'HICAZ:4:1:3+{expected}+urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08+@1@x'"
                )
            }
            _ => panic!("unexpected order after account resolution"),
        };
        Ok(envelope(n, &format!("HIRMG:2:2+0010::OK'{data}")))
    }
}

/// Checks success or failure as well as which orders were actually transmitted.
async fn exercise(
    directory: Directory,
    policy: char,
    national: &'static str,
    iban: &'static str,
    expected: Option<&'static str>,
) {
    let result = transactions(Bank {
        policy,
        national,
        iban,
        directory,
        expected,
        turnover_reply: None,
        exchanges: AtomicUsize::new(0),
    })
    .await;
    assert_eq!(result.is_ok(), expected.is_some(), "{result:?}");
}

/// Retrieves one period and checks that no order was skipped or retried.
async fn transactions(bank: Bank) -> Result<Vec<TurnoverPage<TurnoverReport>>, Error> {
    let exchanges = 1
        + usize::from(matches!(bank.directory, Directory::Lookup(..)))
        + usize::from(bank.expected.is_some());
    let mut client = Client::new(
        bank,
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("synthetic login"),
        crate::client::login::LoginStep::Ready(_)
    ));
    let id = *client.accounts().next().expect("fixture account").0;
    let result = client
        .transactions(
            &id,
            None,
            None,
            TurnoverFormat::Camt052("urn:iso:std:iso:20022:tech:xsd:camt.052.001.08"),
        )
        .await;
    assert_eq!(
        client.transport.exchanges.load(Ordering::Relaxed),
        exchanges
    );
    result
}

/// DKB and ING can return a `camt.052` document even with `3010`.
#[tokio::test]
async fn preserves_hicaz_with_no_entries() {
    let query = |data: &str| {
        transactions(Bank {
            policy: 'N',
            national: NATIONAL,
            iban: "DE00123",
            directory: Directory::Complete,
            expected: Some(PAIR),
            turnover_reply: Some(format!(
                "HIRMG:2:2+3060::Warning'HIRMS:3:2:3+3010::Empty'{data}"
            )),
            exchanges: AtomicUsize::new(0),
        })
    };
    let descriptor = "urn?:iso?:std?:iso?:20022?:tech?:xsd?:camt.052.001.08";
    let empty = query("").await.expect("explicit empty result");
    assert!(matches!(empty.as_slice(), [page] if !page.more && page.records.is_empty()));
    for invalid in [
        format!("HICAZ:4:1:2+{PAIR}+{descriptor}+@1@x'"),
        format!("HICAZ:4:1:3+DE00456:ABCDEF12+{descriptor}+@1@x'"),
        format!("HICAZ:4:1:3+{PAIR}+other+@1@x'"),
        format!("HICAZ:4:1:3+{PAIR}+{descriptor}'"),
        format!("HIRMS:4:2:3+3040::More:cursor'HICAZ:5:1:3+{PAIR}+{descriptor}+@1@x'"),
    ] {
        assert!(query(&invalid).await.is_err(), "{invalid}");
    }
    let pages = query(&format!("HICAZ:4:1:3+{PAIR}+{descriptor}+@4@<r/>+@1@p'"))
        .await
        .expect("period document with no entries");
    let [page] = pages.as_slice() else {
        panic!("expected one page")
    };
    assert!(!page.more);
    let [TurnoverReport::Camt052(report)] = page.records.as_slice() else {
        panic!("expected one camt document")
    };
    assert_eq!(report.booked, [b"<r/>"]);
    assert_eq!(report.pending.as_deref(), Some(b"p".as_slice()));
}

/// DKB answers `HKSPA:3` with the matching `HISPA` version from the index.
#[tokio::test]
async fn discovers_kti_from_hispa3() {
    let reply = "HIRMS:3:2:3+0020::OK'HISPA:4:3:3+J:DE00123:ABCDEF12:123:01:280:10020030'";
    exercise(Directory::Lookup(2, reply), 'N', NATIONAL, "", None).await;
    exercise(Directory::Lookup(3, reply), 'N', NATIONAL, "", Some(PAIR)).await;
}

/// The DKB version convention also applies to the index entry for `HKSPA:2`.
#[tokio::test]
async fn discovers_kti_from_hispa2() {
    let reply = "HIRMS:3:2:3+0020::OK'HISPA:4:2:3+J:DE00123:ABCDEF12:123:01:280:10020030'";
    exercise(Directory::Lookup(3, reply), 'N', NATIONAL, "", None).await;
    exercise(Directory::Lookup(2, reply), 'N', NATIONAL, "", Some(PAIR)).await;
}

/// Applies national permission to both complete UPD and discovered identifiers.
#[tokio::test]
async fn policy_selects_exact_kti() {
    let lookup = Directory::Lookup(
        3,
        concat!(
            "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE00456:OTHERB12:123:02:280:10020030",
            "+J:DE00789:THIRDB12:123:01:280:10020030+J:DE00123:ABCDEF12:123:01:280:10020030'"
        ),
    );
    for (policy, expected) in [('N', PAIR), ('J', BOTH)] {
        exercise(
            Directory::Complete,
            policy,
            NATIONAL,
            "DE00123",
            Some(expected),
        )
        .await;
        exercise(lookup, policy, NATIONAL, "DE00123", Some(expected)).await;
        exercise(lookup, policy, "", "DE00123", Some(expected)).await;
    }
}

/// Requires national permission for unlisted discovery or a matched non-SEPA row.
#[tokio::test]
async fn domestic_only_requires_national_permission() {
    let non_sepa = Directory::Lookup(
        3,
        "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+N:::123:01:280:10020030'",
    );
    for (policy, expected) in [('N', None), ('J', Some("::123:01:280:10020030"))] {
        exercise(Directory::Unlisted, policy, NATIONAL, "DE00123", expected).await;
        exercise(non_sepa, policy, NATIONAL, "", expected).await;
    }
}

/// Never falls back to domestic identifiers after unsuccessful discovery.
#[tokio::test]
async fn failed_discovery_blocks_turnover() {
    for (iban, reply) in [
        (
            "",
            "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE00456:OTHERB12:123:02:280:10020030'",
        ),
        (
            "",
            concat!(
                "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE00789:THIRDB12:123:01:280:10020030",
                "+J:DE00123:ABCDEF12:123:01:280:10020030'"
            ),
        ),
        (
            "DE00123",
            "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE00123:ABCDEF12:123:02:280:10020030'",
        ),
        (
            "",
            "HIRMS:3:2:3+9010::Rejected'HISPA:4:1:3+J:DE00123:ABCDEF12:123:01:280:10020030'",
        ),
    ] {
        exercise(Directory::Lookup(3, reply), 'J', NATIONAL, iban, None).await;
    }
}
