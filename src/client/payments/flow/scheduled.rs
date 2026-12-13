//! Checks inventory freshness and pending changes before a payment mutation.

use std::{
    convert::Infallible,
    sync::atomic::{AtomicUsize, Ordering},
};

use sec::Secret;

use super::XML;
use crate::{
    client::{
        Client, Error, capabilities::AccountId, login::LoginStep,
        payments::transfers::document::TransferDocument,
    },
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// Transfer profile accepted for both inventory and amendment.
const FORMAT: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03";

/// Rejects any mutation outside the expected sequence of exchanges.
struct Bank {
    /// Number of messages including login.
    sent: AtomicUsize,
    /// Permitted jobs following login.
    jobs: &'static [&'static str],
}

impl Transport for Bank {
    type Error = Infallible;

    async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.sent.fetch_add(1, Ordering::Relaxed) + 1;
        let outer = parse_message(bytes).expect("message");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("signed payload");
        let job = &inner[1];
        if n > 1 {
            assert_eq!(job.seg_type(), self.jobs[n - 2]);
        }
        let descriptor = FORMAT.replace(':', "?:");
        let account = "DE89370400440532013000:COBADEFFXXX";
        let order = format!(
            "{account}+{descriptor}+@{}@{XML}+A+20300101:M:1:1:20990101",
            XML.len()
        );
        let reply = match job.seg_type() {
            "HKIDN" => format!(
                concat!(
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HISPAS:4:1:4+1+1+1+J:N:N:{}'HICSBS:5:1:4+1+1+1+N:N'",
                    "HICSLS:6:1:4+1+1+1+N'HICSAS:7:1:4+1+1+1+1:30'",
                    "HICDBS:8:1:4+1+1+1+N'HICDAS:9:1:4+1+1+1+N'",
                    "HICDNS:10:1:4+1+1+1+1:0:9999:J:J:J:J:J:J:J:J:J:00:00'",
                    "HIPINS:11:1:4+1+1+0+:::::HKSPA:N:HKCSB:N:HKCSL:N:HKCSA:N:HKCDB:N:HKCDA:N:HKCDN:N'",
                    "HIUPA:12:4:4+12345+4+1'HIUPD:13:6:4+123::280:10020030++12345+1+EUR+Holder++Giro++HKSPA:1'"
                ),
                descriptor
            ),
            "HKSPA" => format!("HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:{account}:123::280:10020030'"),
            "HKCSB" if job.de(5, 0).is_none() => format!(
                "HIRMS:3:2:3+0020::OK+3040::more:cursor'HICSB:4:1:3+{account}+{descriptor}+@1@x+A+J+J'"
            ),
            "HKCSB" => {
                assert_eq!(job.de(5, 0), Some(b"cursor".as_slice()));
                format!("HIRMS:3:2:3+0020::OK'HICSB:4:1:3+{account}+{descriptor}+@1@y+B+J+J'")
            }
            "HKCSA" => {
                assert_eq!(job.de(3, 0), Some(b"A".as_slice()));
                // Receipt is global; the order confirmation itself is scoped.
                "HICSA:3:1:3+A'".into()
            }
            "HKCSL" => {
                assert_eq!(job.de(3, 0), Some(b"A".as_slice()));
                assert!(!job.is_binary(2, 0));
                "HIRMS:3:2:3+0010::queued'".into()
            }
            "HKCDB" => format!("HIRMS:3:2:3+0020::OK'HICDB:4:1:3+{order}++J+J+J'"),
            "HKCDA" => {
                let later = order.replace("10.23", "12.34");
                format!("HIRMS:3:2:3+0020::OK'HICDA:4:1:3+{order}'HICDA:5:1:3+{later}'")
            }
            _ => panic!("unexpected mutation"),
        };
        let body = format!("HIRMG:2:2+0010::OK'{reply}");
        let trailer = parse_message(body.as_bytes()).expect("response").len() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Opens an isolated synthetic payment dialog.
async fn open(jobs: &'static [&'static str]) -> (Client<Bank>, AccountId) {
    let mut client = Client::new(
        Bank {
            jobs,
            sent: AtomicUsize::new(0),
        },
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("login"),
        LoginStep::Ready(_)
    ));
    let id = *client.accounts().next().expect("debtor").0;
    (client, id)
}

/// An unchanged order ID does not authorize cancellation from a stale row.
#[tokio::test]
async fn deletion_requires_a_fresh_snapshot_even_without_data_echo() {
    let (mut client, id) = open(&[
        "HKSPA", "HKCSB", "HKCSB", "HKSPA", "HKCSB", "HKCSB", "HKSPA", "HKCSA", "HKSPA", "HKCSB",
        "HKCSB", "HKCSL",
    ])
    .await;
    let old = client
        .scheduled_transfers(&id)
        .await
        .expect("initial inventory")
        .remove(0);
    let day = crate::client::banking_now()
        .expect("bank clock")
        .date()
        .checked_add(jiff::Span::new().days(7))
        .expect("scheduled date");
    let xml = XML.replace("1999-01-01", &day.to_string());
    let doc = TransferDocument::new(FORMAT, xml.as_bytes()).expect("payment");
    let receipt = client
        .amend_scheduled_transfer(&id, "A", doc)
        .await
        .expect("amended");
    assert_eq!(receipt.feedback[0].message.code(), "0010");
    assert_eq!(receipt.orders[0].order_id.as_deref(), Some("A"));
    assert!(client.cancel_scheduled_transfer(&old).await.is_err());
    let fresh = client
        .scheduled_transfers(&id)
        .await
        .expect("updated inventory")
        .remove(0);
    let feedback = client
        .cancel_scheduled_transfer(&fresh)
        .await
        .expect("first page still current");
    assert_eq!(feedback[0].message.code(), "0010");
    assert!(client.cancel_scheduled_transfer(&fresh).await.is_err());
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 13);
}

/// A future amount change must be reviewed before changing the current end date.
#[tokio::test]
async fn pending_standing_change_prevents_submission() {
    let (mut client, id) = open(&["HKSPA", "HKCDB", "HKSPA", "HKCDA"]).await;
    assert!(matches!(
        client.amend_standing_order_end(&id, "A", None).await,
        Err(Error::Unsupported(_))
    ));
    assert_eq!(client.transport.sent.load(Ordering::Relaxed), 5);
}
