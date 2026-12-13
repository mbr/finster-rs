//! Checks binding of an imported AZV batch to its parameters and outer order.

use super::{order, policy};
use crate::{
    client::payments::transfers::document::TransferDocument,
    field::schema::layouts::KontoverbindungInternationalV1, parse_message,
};

/// Imported AZV document profile for the fixture.
const FORMAT: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09";
/// An immediate AZV payment containing two individual EUR instructions.
const XML: &str = include_str!("batch.xml");

/// Constructs a bank-confirmed ordering account for the AZV wrapper.
fn account() -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: Some("DE89370400440532013000".parse().expect("IBAN")),
        bic: Some("TESTDEFFXXX".parse().expect("BIC")),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    }
}

#[test]
fn wraps_original_batch_and_derives_sum_from_amounts() {
    let rows = parse_message(b"HIAUPS:6:1:3+1+1+0+2:J:N:12500,::N:::urn?:iso?:std?:iso?:20022?:tech?:xsd?:pain.001.001.09'").expect("bank parameters");
    let limits = policy(&rows[0], FORMAT).expect("supports AZV batch");
    let doc = TransferDocument::new(FORMAT, XML.as_bytes()).expect("XML");
    let wrapper = order(account(), limits, doc).expect("allowed batch");
    assert_eq!(wrapper.azv_pain_message, XML.as_bytes());
    assert_eq!(
        wrapper.summenfeld.expect("batch total").value.to_string(),
        "30,35"
    );
    assert!(policy(&rows[0], "urn:unknown").is_err());
    for (old, new) in [
        ("NURG", "SEPA"),
        ("1999-01-01", "2030-01-01"),
        ("TESTDEFFXXX", "OTHERBIC"),
        ("20.25", "12500.00"),
        (
            "20.25</InstdAmt></Amt>",
            "20.25</InstdAmt></Amt><XchgRateInf><XchgRate>1.2</XchgRate></XchgRateInf>",
        ),
        ("</SvcLvl>", "</SvcLvl><CtgyPurp><Cd>SALA</Cd></CtgyPurp>"),
        ("</CdtrAcct>", "</CdtrAcct><Purp><Cd>SALA</Cd></Purp>"),
        (
            "</CdtrAcct>",
            "</CdtrAcct><InstrForDbtrAgt>Notes</InstrForDbtrAgt>",
        ),
        (
            "</InitgPty>",
            "<PstlAdr><Ccy>USD</Ccy></PstlAdr></InitgPty>",
        ),
        ("</Id></DbtrAcct>", "</Id><Ccy>USD</Ccy></DbtrAcct>"),
    ] {
        let xml = XML.replace(old, new);
        let doc = TransferDocument::new(FORMAT, xml.as_bytes()).expect("XML");
        assert!(order(account(), policy(&rows[0], FORMAT).expect("policy"), doc).is_err());
    }
    let mixed = XML.replace(
        "20.25</InstdAmt></Amt>",
        "20.25</InstdAmt><EqvtAmt><Amt Ccy=\"EUR\">20.25</Amt><CcyOfTrf>USD</CcyOfTrf></EqvtAmt></Amt>",
    );
    assert!(TransferDocument::new(FORMAT, mixed.as_bytes()).is_err());
}
