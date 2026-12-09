//! Fixtures for critical document, parameter and receipt boundaries.

use super::{document::TransferDocument, policy::Policy, receipt};
use crate::{
    dialog::request::{ResponseCode, ResponseSegments},
    parse_message,
};

/// The fixture's declared ISO message namespace.
const FORMAT: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03";
/// Payment envelope with a declared total and exactly one payment group.
const XML: &str = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"><CstmrCdtTrfInitn><GrpHdr><NbOfTxs>2</NbOfTxs><CtrlSum>10.21</CtrlSum></GrpHdr><PmtInf><PmtMtd>TRF</PmtMtd><ReqdExctnDt>1999-01-01</ReqdExctnDt><DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct><DbtrAgt><FinInstnId><BIC>TESTBIC1</BIC></FinInstnId></DbtrAgt><CdtTrfTxInf><Amt><InstdAmt Ccy="EUR">0.11</InstdAmt></Amt></CdtTrfTxInf><CdtTrfTxInf><Amt><InstdAmt Ccy="EUR">10.10</InstdAmt></Amt></CdtTrfTxInf></PmtInf></CstmrCdtTrfInitn></Document>"#;

/// Derives exact totals and rejects inconsistent headers or account binding.
#[test]
fn validates_transaction_data_against_summary_and_bank_limits() {
    let d = TransferDocument::new(FORMAT, XML.as_bytes()).expect("payment document");
    let s = d
        .inspect("DE123", Some("TESTBIC1"))
        .expect("matching account");
    assert_eq!((s.cents, s.count), (1021, 2));
    assert!(d.single_account("DE123", Some("TESTBIC1")).is_err());
    assert!(d.inspect("DE123", Some("WRONGBIC")).is_err());
    for (from, to) in [
        ("10.21", "10.20"),
        ("10.10", "10.105"),
        ("NbOfTxs>2", "NbOfTxs>1"),
        ("Ccy=\"EUR\"", "Ccy=\"USD\""),
    ] {
        let forged = XML.replace(from, to);
        assert!(
            TransferDocument::new(FORMAT, forged.as_bytes())
                .expect("well-formed XML")
                .inspect("DE123", Some("TESTBIC1"))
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
    let mut changed = reply("0010");
    changed.data = parse_message(b"HICSA:5:1:3+NEW+OLD'").expect("bank reply");
    assert!(receipt("HKCSA", 1, Some("OTHER"), changed).is_err());
    for partial in ["3000", "3001", "3042", "3210", "3220"] {
        let mut mixed = reply("0010");
        mixed.codes.push(ResponseCode::new(
            partial.into(),
            "partial or failed execution".into(),
        ));
        assert!(receipt("HKIPZ", 2, None, mixed).is_err());
    }
}
