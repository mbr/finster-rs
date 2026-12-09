//! Reads standing transfer terms across the FinTS binary boundary.

use crate::{client::payments::standing::StandingOrder, segments::hi::Hicdb1, wire::parse_message};

#[test]
fn inventory_terms_bind_debtor_and_decode_the_single_creditor() {
    let urn = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03";
    let xml = format!(
        r#"<Document xmlns="{urn}"><CstmrCdtTrfInitn><GrpHdr><NbOfTxs>1</NbOfTxs></GrpHdr><PmtInf><PmtMtd>TRF</PmtMtd><ReqdExctnDt>1999-01-01</ReqdExctnDt><DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct><DbtrAgt><FinInstnId><BIC>TESTBIC1</BIC></FinInstnId></DbtrAgt><CdtTrfTxInf><Amt><InstdAmt Ccy="EUR">75.34</InstdAmt></Amt><Cdtr><Nm>Example &amp; Sons</Nm></Cdtr><CdtrAcct><Id><IBAN>DE456</IBAN></Id></CdtrAcct><RmtInf><Ustrd>rent+tax</Ustrd></RmtInf></CdtTrfTxInf></PmtInf></CstmrCdtTrfInitn></Document>"#
    );
    let wire = format!(
        "HICDB:6:1:3+DE123:TESTBIC1+{}+@{}@{xml}+id+20260915:M:1:15'",
        urn.replace(':', "?:"),
        xml.len()
    );
    let row = parse_message(wire.as_bytes()).expect("binary inventory")[0]
        .decode_as::<Hicdb1>()
        .expect("standing order");
    let mut order = StandingOrder::from(row);
    let terms = order.payment_terms().expect("payment terms");
    assert_eq!(terms.cents, 7534);
    assert_eq!(terms.recipient, "Example & Sons");
    assert_eq!(terms.recipient_iban.as_str(), "DE456");
    assert_eq!(terms.remittance, ["rent+tax"]);
    order.debtor.iban = Some("DE789".parse().expect("another account"));
    assert!(order.payment_terms().is_err());
}
