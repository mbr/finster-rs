//! Scripted C.8 dialog with ordered job expectations and no external I/O.

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use sec::Secret;

use super::{AppointmentPreferences, MessageOptions};
use crate::{client::Client, dialog::DialogConfig, parse_message, transport::Transport};

/// Dialog-local capabilities and job-specific PIN/TAN rules.
const PARAMETERS: &str = concat!(
    "HIRMG:2:2+0010::Received'",
    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
    "HIKIAS:4:4:4+1+1+1'HIINFS:5:4:4+1+1+1'HIKDMS:6:5:4+1+1+1+10'HITMVS:7:3:4+1+1+1'",
    "HIPINS:8:1:4+1+1+0+:::::HKKIA:N:HKINF:N:HKKDM:N:HKTMV:N'",
    "HIUPA:9:4:4+12345+4+1'",
    "HIUPD:10:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKTMV:1'"
);

/// Verifies that every mutation is submitted exactly once.
struct Peer(Arc<AtomicUsize>);

impl Transport for Peer {
    type Error = Infallible;
    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        let (expected, body) = match n {
            1 => ("HKIDN:", PARAMETERS),
            2 => (
                "HKKIA:3:4'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:next'HIKIA:4:4:3+CAT:Heading:T'",
            ),
            3 => (
                "HKKIA:3:4++next'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Done'HIKIA:4:4:3+PLV:Prices:F'",
            ),
            4 => (
                "HKINF:3:4+PLV'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Done'HIINF:4:4:3+PLV:Price list'",
            ),
            5 => (
                "HKKDM:3:5++Hello'",
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0010::Received'",
            ),
            6 => (
                "HKTMV:3:3+1234567::280:10020030'",
                "HIRMG:2:2+0010::Received'",
            ),
            _ => panic!("unexpected or repeated exchange {n}"),
        };
        let outer = parse_message(request).expect("signed envelope");
        let signed = outer[2].de(0, 0).expect("signed content");
        assert!(
            signed
                .windows(expected.len())
                .any(|w| w == expected.as_bytes()),
            "unexpected job at exchange {n}"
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
async fn selects_current_offer_and_requires_job_level_receipt() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut client = Client::new(
        Peer(calls.clone()),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("initialize"),
        crate::client::login::LoginStep::Ready(_)
    ));
    assert_eq!(
        client
            .bank_information("PLV", None)
            .await
            .expect("electronic document")
            .as_deref(),
        Some("Price list")
    );
    client
        .send_customer_message("Hello".into(), MessageOptions::default())
        .await
        .expect("message received");
    let id = *client.capabilities().accounts().next().expect("account").0;
    assert!(
        client
            .request_appointment(&id, AppointmentPreferences::default())
            .await
            .is_err()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 6);
}
