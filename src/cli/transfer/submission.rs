//! Exercises the CLI's payee policy against a synthetic PIN/TAN bank.

use std::{
    convert::Infallible,
    io::Write,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

use buchfink::pain001;
use finster::{
    client::{auth::integration::Authorization, login::LoginStep},
    dialog::DialogConfig,
    parse_message,
};
use sec::Secret;

use super::{Client, Error, EuroTransfer, TransferReceipt, Transport, submit};

/// One app method, one instant transfer format and mandatory verification.
const PARAMETERS: &str = concat!(
    "HIBPA:4:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
    "HITANS:5:7:4+1+1+1+N:N:0:900:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:2:0:0::J'",
    "HIIPZS:6:2:4+1+1+1+N:ABCD:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.03'",
    "HISPAS:7:1:4+1+1+1+J:N:N:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.03'",
    "HIPINS:8:1:4+1+1+0+:::::HKIPZ:J:HKSPA:N:HKVPP:N:HKVPA:N'",
    "HIVPPS:9:1:4+1+1+0+0:N:S:J:J:urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.002.001.10:HKIPZ'",
    "HIVPAS:10:1:4+1+1+0'",
);

/// Returns a correlated exact match with repeated notices mentioning nonmatches.
fn report(xml: &[u8]) -> String {
    let mut reader = pain001::Reader::new(xml).expect("payment");
    let payment = reader
        .records()
        .next()
        .expect("payment group")
        .expect("valid group");
    let message = &reader.header().message_id;
    let reference = &payment.transactions[0].end_to_end_id;
    let data = format!(
        r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.002.001.10"><CstmrPmtStsRpt>
        <GrpHdr><MsgId>R</MsgId><CreDtTm>2025-01-01T12:00:00Z</CreDtTm></GrpHdr>
        <OrgnlGrpInfAndSts><OrgnlMsgId>{message}</OrgnlMsgId><OrgnlMsgNmId>pain.001.001.03</OrgnlMsgNmId>
        <StsRsnInf><AddtlInf>RVNM - No match</AddtlInf><AddtlInf>RVNM - No match</AddtlInf></StsRsnInf></OrgnlGrpInfAndSts>
        <OrgnlPmtInfAndSts><TxInfAndSts><OrgnlEndToEndId>{reference}</OrgnlEndToEndId><TxSts>RCVC</TxSts></TxInfAndSts></OrgnlPmtInfAndSts>
        </CstmrPmtStsRpt></Document>"#
    );
    format!(
        "@1@x+++urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.002.001.10+@{}@{data}+",
        data.len()
    )
}

/// Accepts one check, at most one continuation and one app status poll.
struct Bank<'a> {
    /// Number of requests including discovery and login.
    calls: &'a AtomicUsize,
    /// Original payment bytes for comparison at acknowledgment.
    payment: OnceLock<Vec<u8>>,
    /// Single nonmatching result instead of an exact-match report.
    mismatch: Option<&'a str>,
}

impl Transport for Bank<'_> {
    type Error = Infallible;

    async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
        let outer = parse_message(wire).expect("frame");
        let inner = parse_message(outer[2].de(0, 0).expect("container")).expect("orders");
        let jobs = &inner[1..inner.len() - 1];
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let reply;
        let body = match call {
            0 => {
                reply = format!("HIRMG:2:2+0010::OK'HIRMS:3:2:4+3920::Allowed:900'{PARAMETERS}");
                &reply
            }
            1 => "HIRMG:2:2+0100::Closed'",
            2 => {
                reply = format!(
                    "HIRMG:2:2+0020::OK+3076::Exempt'HIRMS:3:2:4+3920::Allowed:900'{PARAMETERS}\
                     HITAN:11:7:5+4++noref+nochallenge'HIUPA:12:4:4+12345+4+0'\
                     HIUPD:13:6:4+123::280:10020030++12345+1+EUR+Holder++Giro++HKIPZ:1+HKSPA:1'"
                );
                &reply
            }
            3 => {
                assert_eq!(jobs[0].seg_type(), "HKSPA");
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HISPA:4:1:3+J:DE09000000000000000001:TESTDEFFXXX:123::280:10020030'"
            }
            4 => {
                assert!(
                    jobs.iter()
                        .map(|s| s.seg_type())
                        .eq(["HKVPP", "HKIPZ", "HKTAN"])
                );
                let xml = jobs[1].de(2, 0).expect("payment");
                self.payment.set(xml.to_vec()).expect("first payment");
                let result = self.mismatch.map_or_else(|| report(xml), str::to_owned);
                reply = format!(
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3090::Review'HIVPP:4:1:3+{result}+Notice'HIRMS:5:2:5+3945::Invalidated'"
                );
                &reply
            }
            5 => {
                assert!(self.mismatch.is_none());
                assert!(
                    jobs.iter()
                        .map(|s| s.seg_type())
                        .eq(["HKVPA", "HKIPZ", "HKTAN"])
                );
                assert_eq!(jobs[0].de(0, 0), Some(b"x".as_slice()));
                assert_eq!(jobs[1].de(2, 0), self.payment.get().map(Vec::as_slice));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Confirmed'HIRMS:4:2:4+3955::Approve'HITAN:5:7:5+4++ref+Check amount'"
            }
            6 => {
                assert_eq!(jobs.len(), 1);
                assert_eq!(jobs[0].seg_type(), "HKTAN");
                assert_eq!(jobs[0].de(0, 0), Some(b"S".as_slice()));
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::Done'HIIPZ:4:2:3+ID++7'HITAN:5:7:3+S++ref'"
            }
            _ => panic!("unexpected replay"),
        };
        let (dialog, n, profile) = if call < 2 {
            ("probe", call + 1, 1)
        } else {
            ("jobs", call - 1, 2)
        };
        let end = parse_message(body.as_bytes()).expect("reply").len() + 2;
        let tail = format!(
            "+300+{dialog}+{n}+{dialog}:{n}'HNVSK:998:3+PIN:{profile}+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{body}'HNHBS:{end}:1+{n}'",
            body.len()
        );
        Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
    }
}

/// Runs one headless submission with a saved system ID.
async fn send(
    calls: &AtomicUsize,
    mismatch: Option<&str>,
    output: impl Write,
) -> Result<TransferReceipt, Box<dyn Error>> {
    let mut client = Client::new(
        Bank {
            calls,
            payment: OnceLock::new(),
            mismatch,
        },
        DialogConfig {
            bank_code: "10020030".into(),
            user_id: "12345".into(),
            pin: Secret::new("test".into()),
            system_id: Some("2".into()),
        },
    );
    client.set_authorization(Authorization::headless())?;
    assert!(matches!(client.login().await?, LoginStep::Ready(_)));
    let id = *client.accounts().next().expect("account").0;
    let to = "DE79000000000000000002".parse().expect("creditor");
    let payment = EuroTransfer::new(&to, "Receiver", 1, None)?.instant();
    submit(&mut client, &id, payment, output).await
}

/// Deutsche Bank may require a separate acknowledgment even for an exact match.
#[tokio::test]
async fn exact_match_continues_once_without_notice_arguments() {
    let calls = AtomicUsize::default();
    let mut output = Vec::new();
    let receipt = send(&calls, None, &mut output)
        .await
        .expect("payment receipt");
    assert_eq!(receipt.orders[0].status.as_deref(), Some("7"));
    assert_eq!(calls.load(Ordering::Relaxed), 7);
    assert_eq!(
        String::from_utf8(output).expect("notices"),
        concat!(
            "Payee check: match reported by the bank.\nBank disclosure: \"Notice\"\n",
            "Bank report notice 1: \"RVNM - No match\"\nBank report notice 2: \"RVNM - No match\"\n",
        )
    );
}

/// Neither an undisplayed notice nor a nonmatch can trigger `HKVPA`.
#[tokio::test]
async fn stops_before_confirmation() {
    let calls = AtomicUsize::default();
    let error = send(&calls, None, &mut [0u8; 1][..])
        .await
        .err()
        .expect("output failure");
    assert!(error.to_string().contains("could not display"));
    assert_eq!(calls.load(Ordering::Relaxed), 5);
    for (result, message) in [
        (
            "@1@x+++++DE79000000000000000002::Other::RVMC",
            "close match only",
        ),
        (
            "@1@x+++++DE79000000000000000002::::RVNM",
            "name does not match",
        ),
        (
            "@1@x+++++DE79000000000000000002::::RVNA:timeout",
            "verification unavailable",
        ),
        (
            "+++++DE79000000000000000002::::PDNG",
            "verification pending",
        ),
    ] {
        let calls = AtomicUsize::default();
        let mut output = Vec::new();
        let error = send(&calls, Some(result), &mut output)
            .await
            .err()
            .expect("not an exact match");
        assert!(error.to_string().contains("no approval sent"), "{error}");
        assert!(String::from_utf8_lossy(&output).contains(message));
        assert_eq!(calls.load(Ordering::Relaxed), 5);
    }
}
