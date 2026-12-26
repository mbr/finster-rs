//! Checks period turnover with the HBCI 2.2 layouts (VII.2.1.1).

use std::convert::Infallible;

use jiff::civil::date;
use sec::Secret;

use super::{TurnoverFormat, envelope, swift};
use crate::{
    client::{
        Client,
        capabilities::{Capabilities, CapabilityError},
        login::LoginStep,
    },
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// ING advertises the turnover group immediately after the signature count.
#[test]
fn negotiates_only_the_complete_legacy_layout() {
    let negotiate = |wire: &str| {
        Capabilities::from_init(&parse_message(wire.as_bytes()).expect("parameters"))
            .expect("initialization")
            .negotiate_bank("HIKAZS", &[5, 6, 7])
    };
    assert_eq!(negotiate("HIKAZS:2:5:4+1+1+30:N:N'"), Ok(5));
    assert_eq!(
        negotiate("HIKAZS:2:5:4+1+2+30:J:J'"),
        Err(CapabilityError::MultipleSignatures)
    );
    assert_eq!(
        negotiate("HIKAZS:2:5:4+0+1+30:N:N'"),
        Err(CapabilityError::Unsupported)
    );
    for invalid in [
        "HIKAZS:2:5:4+1+1+1+30:N:N'",
        "HIKAZS:2:5:4+1+1+0:N:N'",
        "HIKAZS:2:5:4+1+1+30:N'",
        "HIKAZS:2:5:4+1+1+30:N:N'HIKAZS:3:6:4+1+1+30:N:N'",
    ] {
        assert_eq!(negotiate(invalid), Err(CapabilityError::InvalidParameters));
    }
    assert_eq!(
        negotiate("HIKAZS:2:5:4+1+1+30:N:N'HIKAZS:3:6:4+1+1+1+30:N:N'"),
        Ok(6)
    );
}

/// Serves two pages for a single national account without discovery.
struct Bank;

impl Transport for Bank {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let outer = parse_message(request).expect("signed envelope");
        let body = outer[2].de(0, 0).expect("container");
        let (n, reply) = match outer[0].de(3, 0).expect("message number") {
            b"1" => (
                1,
                concat!(
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1+300'",
                    "HIKAZS:4:5:4+1+1+30:N:N'HIPINS:5:1:4+1+1+0+:::::HKKAZ:N'",
                    "HIUPA:6:4:4+12345+4+0'",
                    "HIUPD:7:6:4+001:02:280:10020030++12345+1+EUR+Holder++Giro++HKKAZ:1'"
                ),
            ),
            number @ (b"2" | b"3") => {
                let continued = number == b"3";
                let cursor = if continued { "+++next?+" } else { "" };
                let expected = format!("HKKAZ:3:5+001:02:280:10020030+N+20240101{cursor}'");
                let signed = parse_message(body).expect("orders");
                assert_eq!(
                    signed[1..signed.len() - 1],
                    parse_message(expected.as_bytes()).expect("period order")
                );
                if continued {
                    (3, "HIRMS:3:2:3+0020::OK'HIKAZ:4:5:3+@1@b'")
                } else {
                    (2, "HIRMS:3:2:3+3040::More:next?+'HIKAZ:4:5:3+@2@a:+@1@p'")
                }
            }
            _ => panic!("unexpected order"),
        };
        Ok(envelope(n, &format!("HIRMG:2:2+0010::OK'{reply}")))
    }
}

/// ING needs `HKKAZ:5` for MT940 and optional MT942 period retrieval.
#[tokio::test]
async fn preserves_selector_and_swift_fields_across_pages() {
    let mut client = Client::new(
        Bank,
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("initialization"),
        LoginStep::Ready(_)
    ));
    let id = *client.accounts().next().expect("account").0;
    let pages = client
        .transactions(&id, Some(date(2024, 1, 1)), None, TurnoverFormat::Swift)
        .await
        .expect("period turnover");
    assert_eq!(pages.len(), 2);
    assert!(pages[0].more);
    assert_eq!(
        pages[0].records,
        [swift(b"a:".to_vec(), Some(b"p".to_vec()))]
    );
    assert!(!pages[1].more);
    assert_eq!(pages[1].records, [swift(b"b".to_vec(), None)]);
}
