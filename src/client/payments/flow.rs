//! Scripted end-to-end transfer exchanges, including a lost acknowledgement.

mod scheduled;
mod verification;

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use sec::Secret;

use super::transfers::document::TransferDocument;
use crate::{
    client::{Client, Error},
    dialog::DialogConfig,
    parse_message,
    transport::Transport,
};

/// The transfer document is transmitted unchanged, not rebuilt from its summary.
const XML: &str = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"><CstmrCdtTrfInitn><GrpHdr><MsgId>M1</MsgId><CreDtTm>2025-01-02T12:00:00</CreDtTm><NbOfTxs>1</NbOfTxs><CtrlSum>10.23</CtrlSum><InitgPty><Nm>Sender</Nm></InitgPty></GrpHdr><PmtInf><PmtInfId>P1</PmtInfId><PmtMtd>TRF</PmtMtd><ReqdExctnDt>1999-01-01</ReqdExctnDt><Dbtr><Nm>Sender</Nm></Dbtr><DbtrAcct><Id><IBAN>DE89370400440532013000</IBAN></Id></DbtrAcct><DbtrAgt><FinInstnId><BIC>COBADEFFXXX</BIC></FinInstnId></DbtrAgt><CdtTrfTxInf><PmtId><EndToEndId>A1</EndToEndId></PmtId><Amt><InstdAmt Ccy="EUR">10.23</InstdAmt></Amt><Cdtr><Nm>Payee</Nm></Cdtr><CdtrAcct><Id><IBAN>DE12500105170648489890</IBAN></Id></CdtrAcct></CdtTrfTxInf></PmtInf></CstmrCdtTrfInitn></Document>"#;

/// Confirms the precise sequence and rejects any retry of a mutation.
struct Bank {
    /// Number of submitted messages, including login.
    exchanges: Arc<AtomicUsize>,
    /// Supplies a complete UPD pair instead of advertising discovery.
    upd_only: bool,
}

impl Transport for Bank {
    type Error = io::Error;
    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let n = self.exchanges.fetch_add(1, Ordering::Relaxed) + 1;
        let envelope = parse_message(wire).expect("signed envelope");
        let inner =
            parse_message(envelope[2].de(0, 0).expect("container")).expect("signed segments");
        let order = &inner[1];
        let rows = match n {
            1 if self.upd_only => &format!(
                concat!(
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HICCSS:4:1:4+1+1+1'HISPAS:5:1:4+1+1+1+J:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.03'",
                    "HIPINS:6:1:4+1+1+0+:::::HKCCS:N'HIUPA:7:4:4+12345+4+0'",
                    "HIUPD:8:6:4+123::280:10020030+DE89370400440532013000+12345+1+EUR+Holder++Giro++HKCCS:1",
                    r#"{}{{"Ver"?:"01.00","BIC"?:"COBADEFFXXX"}}'"#
                ),
                "+".repeat(999)
            ),
            1 => concat!(
                "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                "HICCSS:4:1:4+1+1+1'HISPAS:5:1:4+1+1+1+J:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.03'",
                "HIPINS:6:1:4+1+1+0+:::::HKCCS:N:HKSPA:N'HIUPA:7:4:4+12345+4+0'",
                "HIUPD:8:6:4+123::280:10020030++12345+1+EUR+Holder++Giro++HKCCS:1+HKSPA:1'"
            ),
            2 if self.upd_only => {
                assert_eq!(order.seg_type(), "HKCCS");
                assert_eq!(order.de(0, 0), Some(&b"DE89370400440532013000"[..]));
                assert_eq!(order.de(0, 1), Some(&b"COBADEFFXXX"[..]));
                "HIRMS:3:2:3+0010::Received+3040::Incomplete:cursor'"
            }
            2 => {
                assert_eq!(order.seg_type(), "HKSPA");
                assert_eq!(order.de(0, 0), Some(&b"123"[..]));
                "HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE89370400440532013000:COBADEFFXXX:123::280:10020030'"
            }
            3 => {
                assert_eq!((order.seg_type(), order.version()), ("HKCCS", 1));
                assert_eq!(order.de(0, 0), Some(&b"DE89370400440532013000"[..]));
                assert_eq!(order.de(2, 0), Some(XML.as_bytes()));
                return Err(io::Error::from(io::ErrorKind::ConnectionReset));
            }
            _ => panic!("unexpected resubmission"),
        };
        let body = format!("HIRMG:2:2+0010::OK'{rows}");
        let trailer = body.matches('\'').count() + 2;
        let tail = format!(
            "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{trailer}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Exercises UPD and discovery, then a lost or inconclusive acknowledgment.
#[tokio::test]
async fn lost_transfer_acknowledgement_is_not_replayed() {
    for upd_only in [false, true] {
        let exchanges = Arc::new(AtomicUsize::new(0));
        let mut client = Client::new(
            Bank {
                exchanges: exchanges.clone(),
                upd_only,
            },
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("test login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client.accounts().next().expect("account").0;
        let doc = TransferDocument::new(
            "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03",
            XML.as_bytes(),
        )
        .expect("document");
        let result = client.send_transfer(&id, doc).await;
        if upd_only {
            assert!(result.is_err());
        } else {
            assert!(matches!(result, Err(Error::Transport(_))));
        }
        assert!(matches!(
            client.send_transfer(&id, doc).await,
            Err(Error::Poisoned)
        ));
        assert_eq!(
            exchanges.load(Ordering::Relaxed),
            if upd_only { 2 } else { 3 }
        );
    }
}
