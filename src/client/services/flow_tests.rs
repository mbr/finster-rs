//! Exercises customer services over one entirely synthetic dialog.

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use crate::{
    client::{Client, Error},
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// Returns a complete PIN/TAN envelope with the bank's own message sequence.
pub(super) fn reply(n: usize, body: &str) -> Vec<u8> {
    let trailer = body.matches('\'').count() + 2;
    let tail = format!(
        "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
        body.len()
    );
    format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes()
}

/// Advertises two queries and drops the response to an address change.
struct CustomerPeer(AtomicUsize);

impl Transport for CustomerPeer {
    type Error = io::Error;
    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        let (expected, body) = match n {
            1 => (
                "HKVVB:",
                concat!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIKDDS:4:1:4+1+1+1'HIADRS:5:1:4+1+1+1'HISZTS:6:1:4+1+1+1'",
                    "HIPINS:7:1:4+1+1+0+:::::HKKDD:N:HKADR:N:HKSZT:N'HIUPA:8:4:4+12345+4+1'",
                    "HIUPD:9:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKKDD:1+HKADR:1'"
                ),
            ),
            2 => (
                "HKSZT:3:1'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::OK'HISZT:4:1+20240229:235959+MEZ'",
            ),
            3 => (
                "HKKDD:3:1+1234567::280:10020030'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIKDD:4:1:3+1++1:Weg:4::12345:Ort'HIKDD:5:1:3+2'",
            ),
            4 => ("HKADR:3:1+1234567::280:10020030+1:Weg:4::12345:Ort'", ""),
            _ => panic!("service unexpectedly replayed"),
        };
        let outer = parse_message(request).expect("synthetic envelope");
        let inner = outer[2].de(0, 0).expect("signed payload");
        assert!(
            inner
                .windows(expected.len())
                .any(|s| s == expected.as_bytes()),
            "unexpected service request at {n}"
        );
        if n == 4 {
            return Err(io::Error::from(io::ErrorKind::ConnectionReset));
        }
        Ok(reply(n, body))
    }
}

#[tokio::test]
async fn resolves_clock_and_customer_order_then_fails_closed_on_lost_mutation_reply() {
    let mut client = Client::new(
        CustomerPeer(AtomicUsize::new(0)),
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
    let clock = client.server_time().await.expect("unreferenced clock");
    assert_eq!(clock.date.to_string(), "2024-02-29");
    assert_eq!(clock.zone, "MEZ");
    let account = *client
        .capabilities()
        .accounts()
        .next()
        .expect("directory")
        .0;
    let owners = client.customer_details(&account).await.expect("owners");
    assert_eq!(owners.len(), 2);
    let change = owners[0].addresses[0].clone();
    assert!(matches!(
        client.change_address(&account, change).await,
        Err(Error::Transport(_))
    ));
    assert!(client.customer_details(&account).await.is_err());
}
