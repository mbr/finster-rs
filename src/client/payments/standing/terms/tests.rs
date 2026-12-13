//! Reads standing transfer terms across the FinTS binary boundary.

use crate::{client::payments::standing::StandingOrder, segments::hi::Hicdb1, wire::parse_message};

#[test]
fn inventory_terms_bind_debtor_and_decode_the_single_creditor() {
    let urn = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03";
    let xml = format!(
        r#"<Document xmlns="{urn}"><CstmrCdtTrfInitn><GrpHdr><MsgId>M1</MsgId><CreDtTm>2025-01-01T10:00:00</CreDtTm><NbOfTxs>1</NbOfTxs><InitgPty><Nm>Example</Nm></InitgPty></GrpHdr><PmtInf><PmtInfId>P1</PmtInfId><PmtMtd>TRF</PmtMtd><ReqdExctnDt>1999-01-01</ReqdExctnDt><Dbtr><Nm>Example</Nm></Dbtr><DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct><DbtrAgt><FinInstnId><BIC>TESTBIC1</BIC></FinInstnId></DbtrAgt><CdtTrfTxInf><PmtId><EndToEndId>E1</EndToEndId></PmtId><Amt><InstdAmt Ccy="EUR">75.34</InstdAmt></Amt><Cdtr><Nm>Example &amp; Sons</Nm></Cdtr><CdtrAcct><Id><IBAN>DE456</IBAN></Id></CdtrAcct><RmtInf><Ustrd>rent+tax</Ustrd><Strd><AddtlRmtInf>Reference</AddtlRmtInf></Strd></RmtInf></CdtTrfTxInf></PmtInf></CstmrCdtTrfInitn></Document>"#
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
    assert!(terms.structured_remittance);
    order.debtor.iban = Some("DE789".parse().expect("another account"));
    assert!(order.payment_terms().is_err());
}
