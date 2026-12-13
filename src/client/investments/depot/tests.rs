//! Synthetic PIN/TAN fixture exercising fragmented binary reports.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicU16, Ordering},
};

use sec::Secret;

use super::HoldingsOptions;
use crate::{
    client::{Client, investments::QuoteQuality},
    dialog::DialogConfig,
    parse_message,
    segments::hk::Hkwpd6,
    transport::Transport,
};

/// Runs one login and two correlated responses for one immutable depot query.
#[derive(Default)]
struct Peer(AtomicU16);

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Infallible> {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        let message = parse_message(request).expect("signed request");
        let body = message
            .iter()
            .find(|s| s.seg_type() == "HNVSD")
            .expect("container")
            .de(0, 0)
            .expect("inner message");
        let signed = parse_message(body).expect("signed segments");
        let inner = if n == 1 {
            concat!(
                "HIRMG:2:2+0010::OK'",
                "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                "HIWPDS:4:6:4+1+1+1+N:N:N'",
                "HIPINS:5:1:4+1+1+0+:::::HKWPD:N'",
                "HIUPA:6:4:4+12345+4+0'",
                "HIUPD:7:6:4+1234567::280:10020030++12345+1+EUR+Holder++Depot++HKWPD:1'"
            )
        } else {
            let job = signed
                .iter()
                .find(|s| s.seg_type() == "HKWPD")
                .expect("holdings job")
                .decode_as::<Hkwpd6>()
                .expect("valid request");
            assert_eq!(job.depot.number, "1234567");
            assert_eq!(
                job.aufsetzpunkt.as_deref(),
                if n == 2 { None } else { Some("page:2") }
            );
            match n {
                2 => "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:page?:2'HIWPD:4:6:3+@4@AB+''",
                3 => "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIWPD:4:6:3+@2@?Z'",
                _ => panic!("unexpected replay"),
            }
        };
        let trailer = if n == 1 { 8 } else { 5 };
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{inner}'HNHBS:{trailer}:1+{n}'",
            inner.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

#[tokio::test]
async fn respects_depot_permissions_and_assembles_binary_continuations() {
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
    let depot = *client
        .capabilities()
        .accounts()
        .next()
        .expect("fixture depot")
        .0;
    let options = HoldingsOptions {
        quote_quality: Some(QuoteQuality::RealTime),
        ..Default::default()
    };
    client
        .securities_holdings_document(&depot, &options)
        .await
        .expect_err("quality not selectable");
    let statement = client
        .securities_holdings_document(&depot, &HoldingsOptions::default())
        .await
        .expect("both pages");
    assert_eq!(statement.as_deref(), Some(b"AB+'?Z".as_slice()));
}
