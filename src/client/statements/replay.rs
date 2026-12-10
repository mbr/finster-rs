//! Replays a synthetic private-account application and explicit rejection.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use sec::Secret;

use crate::{
    client::Client, dialog::DialogConfig, field::schema::codes::CustomerDecision, parse_message,
    transport::Transport,
};

/// One dialog advertising electronic statements with mandatory declaration.
#[derive(Clone, Default)]
struct Peer(Arc<AtomicUsize>);

impl Transport for Peer {
    type Error = Infallible;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        let outer = parse_message(request).expect("signed envelope");
        let inner = parse_message(outer[2].de(0, 0).expect("message body")).expect("signed orders");
        assert_eq!(outer[0].de(3, 0), Some(n.to_string().as_bytes()));
        assert_eq!(inner[0].seg_type(), "HNSHK");
        let body = match n {
            1 => {
                assert_eq!(inner[1].seg_type(), "HKIDN");
                concat!(
                    "HIRMG:2:2+0010::OK'",
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIEKBS:4:1:4+1+1+1+N:J'HIWEKS:5:1:4+1+1+1+N'",
                    "HIPINS:6:1:4+1+1+0+:::::HKEKB:N:HKWEK:N'HIUPA:7:4:4+12345+4+0'",
                    "HIUPD:8:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKEKB:1+HKWEK:1'"
                )
            }
            2 => {
                assert_eq!(inner[1].seg_type(), "HKEKB");
                assert_eq!(inner[1].de(0, 2), Some(&b"1234567"[..]));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::OK'HIEKB:4:1:3+Terms ?+ fees+@3@abc+R1'"
            }
            3 => {
                assert_eq!(inner[1].seg_type(), "HKWEK");
                assert_eq!(inner[1].de(0, 0), Some(&b"2"[..]));
                assert!(inner[1].de(1, 0).is_none_or(|v| v.is_empty()));
                assert_eq!(inner[1].de(2, 0), Some(&b"abc"[..]));
                assert_eq!(inner[1].de(3, 0), Some(&b"R1"[..]));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Entgegengenommen'"
            }
            _ => panic!("unexpected order or retry"),
        };
        let trailer = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

#[tokio::test]
async fn electronic_statement_application_relays_the_customers_rejection() {
    let peer = Peer::default();
    let mut client = Client::new(
        peer.clone(),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("initialization"),
        crate::client::login::LoginStep::Ready
    ));
    let id = *client
        .capabilities()
        .accounts()
        .next()
        .expect("advertised account")
        .0;
    let result = client
        .enroll_statements(&id, |terms| async move {
            assert_eq!(terms.text, "Terms + fees");
            assert!(!terms.structured);
            CustomerDecision::Rejected
        })
        .await
        .expect("rejection acknowledged");
    assert_eq!(result.decision, Some(CustomerDecision::Rejected));
    assert_eq!(peer.0.load(Ordering::SeqCst), 3);
}
