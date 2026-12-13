//! Exercises the SCC bank-parameter, XML and FinTS envelope boundary.

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use sec::Secret;

use super::{SCC, order};
use crate::{
    client::{Client, Error, debits::document::Pain008},
    dialog::DialogConfig,
    field::schema::layouts::KontoverbindungInternationalV1,
    segments::{Segment, hi::Hisccs1},
    transport::Transport,
    wire::{parse_message, writer::MessageWriter},
};

/// Creates the SCC payment block used at both wire boundaries.
fn fixture(date: &str) -> Vec<u8> {
    format!(r#"<Document xmlns="{SCC}"><CstmrDrctDbtInitn><GrpHdr><NbOfTxs>1</NbOfTxs><CtrlSum>10.23</CtrlSum></GrpHdr><PmtInf><PmtMtd>DD</PmtMtd><PmtTpInf><LclInstrm><Cd>CARD</Cd></LclInstrm></PmtTpInf><ReqdColltnDt>{date}</ReqdColltnDt><CdtrAcct><Id><IBAN>DE89370400440532013000</IBAN></Id></CdtrAcct><CdtrAgt><FinInstnId><BICFI>COBADEFFXXX</BICFI></FinInstnId></CdtrAgt><DrctDbtTxInf><InstdAmt Ccy="EUR">10.23</InstdAmt></DrctDbtTxInf></PmtInf></CstmrDrctDbtInitn></Document>"#).into_bytes()
}

#[test]
fn merchant_submission_binds_the_original_bytes_to_scc_parameters() {
    let xml = fixture("2025-03-30");
    let doc = Pain008::parse(xml.clone(), SCC.into()).expect("SCC payment block");
    let params = || {
        let bpd = format!("HISCCS:4:1:3+1+1+1+J::{}'", SCC.replace(':', "?:"));
        parse_message(bpd.as_bytes()).expect("BPD")[0]
            .decode_as::<Hisccs1>()
            .expect("SCC parameters")
            .parameter_sepa_card_clearing_nachricht_einreichen
    };
    let meta = doc.metadata();
    let account = || KontoverbindungInternationalV1 {
        iban: Some(meta.creditor.iban.clone()),
        bic: Some(meta.creditor.bic.clone()),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    };
    let job = order(account(), &doc, meta.collection_date, params()).expect("eligible SCC order");
    let mut buffer = Vec::new();
    Segment::new(3, job)
        .write_to(&mut MessageWriter::new(&mut buffer))
        .expect("wire order");
    let message = parse_message(&buffer).expect("message");
    assert_eq!(message[0].seg_type(), "HKSCC");
    assert_eq!(message[0].de(1, 0), Some(b"10,23".as_slice()));
    assert!(message[0].is_binary(3, 0));
    assert_eq!(message[0].de(3, 0), Some(xml.as_slice()));
    assert!(
        order(
            account(),
            &doc,
            "2025-03-31".parse().expect("date"),
            params()
        )
        .is_err()
    );
    let mut general_only = params();
    general_only.unterstuetzte_sepadatenformate.clear();
    assert!(order(account(), &doc, meta.collection_date, general_only).is_err());
}

/// Test bank that receives the order but loses its acknowledgement.
struct SilentClearingHouse(Arc<AtomicUsize>);

impl Transport for SilentClearingHouse {
    type Error = io::Error;

    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let outer = parse_message(request).expect("wire request");
        let inner =
            parse_message(outer[2].de(0, 0).expect("signed container")).expect("signed message");
        match self.0.fetch_add(1, Ordering::SeqCst) {
            0 => {
                assert_eq!(inner[1].seg_type(), "HKIDN");
                let profile = SCC.replace(':', "?:");
                let body = format!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'HISCCS:4:1:4+1+1+1+J::{profile}'HIPINS:5:1:4+1+1+0+:::::HKSCC:N'HIUPA:6:4:4+12345+4+0'HIUPD:7:6:4+1234567::280:10020030+DE89370400440532013000+12345+1+EUR+Holder++Merchant++HKSCC:1'"
                );
                let tail = format!(
                    "+300+4711+1+4711:1'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:8:1+1'",
                    body.len()
                );
                Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
            }
            1 => {
                assert_eq!(inner[1].seg_type(), "HKSCC");
                assert_eq!(inner[1].de(1, 0), Some(b"10,23".as_slice()));
                Err(io::Error::from(io::ErrorKind::ConnectionReset))
            }
            _ => panic!("clearing order replayed after lost reply"),
        }
    }
}

#[tokio::test]
async fn lost_merchant_acknowledgement_is_never_retried() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut client = Client::new(
        SilentClearingHouse(calls.clone()),
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    assert!(matches!(
        client.login().await.expect("initialized dialog"),
        crate::client::login::LoginStep::Ready(_)
    ));
    let id = *client.capabilities().accounts().next().expect("merchant").0;
    let today = crate::client::banking_now().expect("bank timezone").date();
    let doc = Pain008::parse(fixture(&today.to_string()), SCC.into()).expect("SCC payment");
    assert!(matches!(
        client.submit_card_clearing(&id, &doc).await,
        Err(Error::Transport(_))
    ));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
