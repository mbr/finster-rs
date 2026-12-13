//! Fixtures for critical document, parameter and receipt boundaries.

use super::{document::TransferDocument, policy::Policy, receipt};
use crate::{
    client::Error,
    dialog::request::{ResponseCode, ResponseSegments},
    parse_message,
};

/// The fixture's declared ISO message namespace.
const FORMAT: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03";
/// Payment envelope with a declared total and exactly one payment group.
const XML: &str = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"><CstmrCdtTrfInitn>
  <GrpHdr><MsgId>M1</MsgId><CreDtTm>2025-01-01T10:00:00</CreDtTm><NbOfTxs>2</NbOfTxs><CtrlSum>10.21</CtrlSum><InitgPty><Nm>Example</Nm></InitgPty></GrpHdr>
  <PmtInf><PmtInfId>P1</PmtInfId><PmtMtd>TRF</PmtMtd><ReqdExctnDt>1999-01-01</ReqdExctnDt>
    <Dbtr><Nm>Example</Nm></Dbtr><DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct><DbtrAgt><FinInstnId><BIC>TESTBIC1</BIC></FinInstnId></DbtrAgt>
    <CdtTrfTxInf><PmtId><EndToEndId>E1</EndToEndId></PmtId><Amt><InstdAmt Ccy="EUR">0.11</InstdAmt></Amt></CdtTrfTxInf>
    <CdtTrfTxInf><PmtId><EndToEndId>E2</EndToEndId></PmtId><Amt><InstdAmt Ccy="EUR">10.10</InstdAmt></Amt></CdtTrfTxInf>
  </PmtInf></CstmrCdtTrfInitn></Document>"#;

/// Derives exact totals and rejects inconsistent headers or account binding.
#[test]
fn validates_transaction_data_against_summary_and_bank_limits() {
    let d = TransferDocument::new(FORMAT, XML.as_bytes()).expect("payment document");
    let s = d
        .inspect("DE123", Some("TESTBIC1"))
        .expect("matching account");
    assert_eq!((s.cents, s.count), (1021, 2));
    assert!(s.has_control_sum);
    assert!(d.single_account("DE123", Some("TESTBIC1")).is_err());
    assert!(d.inspect("DE123", Some("WRONGBIC")).is_err());
    for (from, to) in [
        ("10.21", "10.20"),
        ("10.10", "10.105"),
        ("10.10", "10.100"),
        ("10.21", "10.210"),
        ("</PmtId>", "</PmtId><PmtTpInf/>"),
        ("</PmtMtd>", "</PmtMtd><NbOfTxs>1</NbOfTxs>"),
        ("</PmtMtd>", "</PmtMtd><CtrlSum>10.22</CtrlSum>"),
        (
            "</PmtMtd>",
            "</PmtMtd><PmtTpInf><SvcLvl><Prtry>SEPA</Prtry></SvcLvl></PmtTpInf>",
        ),
        ("NbOfTxs>2", "NbOfTxs>1"),
        ("Ccy=\"EUR\"", "Ccy=\"USD\""),
    ] {
        let forged = XML.replace(from, to);
        assert!(
            TransferDocument::new(FORMAT, forged.as_bytes())
                .and_then(|doc| doc.inspect("DE123", Some("TESTBIC1")))
                .is_err()
        );
    }
    for (max, ok) in [(1, false), (2, true)] {
        let wire = format!("HICCMS:4:1:3+1+1+1+{max}:J:N'");
        let segments = parse_message(wire.as_bytes()).expect("bank parameter");
        let p = Policy::decode("HKCCM", 1, &segments[0]).expect("batch constraints");
        assert!(p.total);
        assert_eq!(p.check("HKCCM", &s).is_ok(), ok);
    }
}

/// Neither a valid first group nor a familiar URN suffix authorizes extra data.
#[test]
fn requires_one_complete_payment_group_in_the_declared_format() {
    let (_, tail) = XML.split_once("<PmtInf>").expect("first group");
    let (body, _) = tail.split_once("</PmtInf>").expect("end of first group");
    let two = XML.replace("</PmtInf>", &format!("</PmtInf><PmtInf>{body}</PmtInf>"));
    let trailing = format!("{XML}<Document/>");
    let wrong = XML.replace(FORMAT, "other:pain.001.001.03");
    let split = XML.replace("DE123", "DE<!-- split -->123");
    for value in [two, trailing, wrong, split] {
        assert!(TransferDocument::new(FORMAT, value.as_bytes()).is_err());
    }
    let other = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09";
    assert!(TransferDocument::new(other, XML.as_bytes()).is_err());
}

/// Zero means unlimited, not a prohibition on scheduled batches.
#[test]
fn scheduled_batch_limits_distinguish_zero_and_one() {
    let execution_date = crate::client::banking_now()
        .expect("bank clock")
        .date()
        .checked_add(jiff::Span::new().days(7))
        .expect("scheduled date");
    let xml = XML.replace("1999-01-01", &execution_date.to_string());
    let mut summary = TransferDocument::new(FORMAT, xml.as_bytes())
        .expect("batch")
        .inspect("DE123", Some("TESTBIC1"))
        .expect("matching debtor");
    for (max, allowed) in [(0, true), (1, false), (2, true)] {
        let wire = format!("HICMES:4:1:3+1+1+1+1:30:{max}:N:N'");
        let segments = parse_message(wire.as_bytes()).expect("bank parameter");
        let policy = Policy::decode("HKCME", 1, &segments[0]).expect("batch constraints");
        assert_eq!(policy.check("HKCME", &summary).is_ok(), allowed);
        summary.has_control_sum = false;
        assert!(policy.check("HKCME", &summary).is_err());
        summary.has_control_sum = true;
    }
}

/// The current ID can differ only if the previous ID identifies our request.
#[test]
fn scheduled_amendment_needs_one_disposition_and_the_requested_id() {
    let reply = |fields: &str| ResponseSegments {
        codes: vec![ResponseCode::new("0010".into(), "accepted".into())],
        data: parse_message(format!("HICSA:5:1:3+{fields}'").as_bytes()).expect("confirmation"),
    };
    for (fields, id) in [("A", "A"), ("B+A", "B")] {
        let r = receipt("HKCSA", 1, Some("A"), reply(fields)).expect("confirmed");
        assert_eq!(r.orders[0].order_id.as_deref(), Some(id));
    }
    for fields in ["B", "B+C", "A+C"] {
        assert!(matches!(
            receipt("HKCSA", 1, Some("A"), reply(fields)),
            Err(Error::Unconfirmed { .. })
        ));
    }
    for extra in ["0010", "0020"] {
        let mut r = reply("A");
        r.codes.push(ResponseCode::new(extra.into(), String::new()));
        assert!(matches!(
            receipt("HKCSA", 1, Some("A"), r),
            Err(Error::Unconfirmed { .. })
        ));
    }
}

/// Never treats continuation, explicit failure, or another version as success.
#[test]
fn confirms_only_correlated_versioned_instant_status() {
    let reply = |code: &str| ResponseSegments {
        codes: vec![ResponseCode::new(code.to_owned(), "bank feedback".into())],
        data: parse_message(b"HIIPZ:5:2:3+ORDER7+4+1'").expect("bank reply"),
    };
    let r = receipt("HKIPZ", 2, None, reply("3045")).expect("status follows");
    assert_eq!(r.orders[0].order_id.as_deref(), Some("ORDER7"));
    assert!(receipt("HKIPZ", 1, None, reply("3045")).is_err());
    assert!(receipt("HKIPZ", 2, None, reply("3001")).is_err());
    assert!(receipt("HKIPZ", 2, None, reply("3040")).is_err());
    for partial in ["3000", "3001", "3042", "3210", "3220"] {
        let mut mixed = reply("0010");
        mixed.codes.push(ResponseCode::new(
            partial.into(),
            "partial or failed execution".into(),
        ));
        assert!(receipt("HKIPZ", 2, None, mixed).is_err());
    }
}
