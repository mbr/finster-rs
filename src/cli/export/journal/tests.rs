//! Synthetic bank reports for journal conversion and hledger interoperability.

use std::{
    io::Write,
    process::{Command, Stdio},
};

use buchfink_export::camt::NAMESPACE;

use super::render;

/// One report addressed to a synthetic account.
fn report(entries: &str) -> Vec<u8> {
    format!(
        "<Document xmlns='{NAMESPACE}'><BkToCstmrAcctRpt>
        <GrpHdr><MsgId>01</MsgId><CreDtTm>2025-03-03T11:00:00Z</CreDtTm></GrpHdr>
        <Rpt><Id>1</Id><Acct><Id><IBAN>DE00123</IBAN></Id></Acct>{entries}</Rpt>
        </BkToCstmrAcctRpt></Document>"
    )
    .into_bytes()
}

/// A debit, including bank text that could otherwise alter journal syntax.
const PURCHASE: &str = "<Ntry>
    <NtryRef>001</NtryRef><Amt Ccy='EUR'>12.30</Amt><CdtDbtInd>DBIT</CdtDbtInd>
    <Sts><Cd>BOOK</Cd></Sts><BookgDt><DtTm>2025-03-01T23:59:00-03:00</DtTm></BookgDt>
    <ValDt><Dt>2025-03-02</Dt></ValDt><AcctSvcrRef>REF-001</AcctSvcrRef>
    <BkTxCd><Prtry><Cd>001</Cd></Prtry></BkTxCd>
    <NtryDtls><TxDtls>
        <Refs><EndToEndId>0004</EndToEndId><TxId>005</TxId></Refs>
        <RltdPties>
            <Dbtr><Pty><Nm>Holder</Nm></Pty></Dbtr>
            <Cdtr><Pty><Nm>* Shop</Nm></Pty></Cdtr>
            <CdtrAcct><Id><IBAN>DE00456</IBAN></Id></CdtrAcct>
        </RltdPties>
        <RmtInf><Ustrd>Order; 123</Ustrd><Ustrd>at 12:45</Ustrd>
            <Strd><CdtrRefInf><Ref>0009</Ref></CdtrRefInf></Strd></RmtInf>
        <AddtlTxInf>Note&#10;include other.journal, tag: no</AddtlTxInf>
    </TxDtls></NtryDtls></Ntry>";

/// A credit with a partial breakdown. The reversal flag must not negate it.
const BATCH: &str = "<Ntry>
    <Amt Ccy='USD'>10.12345</Amt><CdtDbtInd>CRDT</CdtDbtInd><RvslInd>true</RvslInd>
    <Sts><Cd>BOOK</Cd></Sts><BookgDt><Dt>2025-03-02</Dt></BookgDt>
    <BkTxCd><Prtry><Cd>002</Cd></Prtry></BkTxCd>
    <NtryDtls><Btch><NbOfTxs>3</NbOfTxs></Btch>
        <TxDtls><Amt Ccy='USD'>2.00</Amt>
            <RltdPties><Dbtr><Pty><Nm>Example</Nm></Pty></Dbtr></RltdPties>
        </TxDtls>
        <TxDtls><RmtInf><Ustrd>Other</Ustrd></RmtInf></TxDtls>
    </NtryDtls></Ntry>";

/// Sorts across documents, retains duplicates and excludes unbooked amounts.
#[test]
fn booked_movements_and_matching_evidence() {
    let pending = PURCHASE.replace("BOOK", "PDNG");
    let (bytes, count) = render(vec![
        report(BATCH),
        report(&format!("{PURCHASE}{pending}{PURCHASE}")),
    ])
    .expect("convert booked entries");
    assert_eq!(count, 3);
    let debit = r"2025-03-01 \* Shop | Order\x3b 123 at 12:45
  ; entry-reference: 001
  ; bank-reference: REF-001
  ; value-date: 2025-03-02
  ; counterparty-iban: DE00456
  ; end-to-end-id: 0004
  ; transaction-id: 005
  ; creditor-reference: 0009
  ; payment-info: Note\ninclude other.journal, tag\x3a no
    assets:bank:DE00123  -12.30 EUR
    equity:unclassified

";
    let credit = "2025-03-02 Batch payment
  ; reversal: yes
  ; payment: Example
  ; payment-amount: 2.00 USD
  ; payment: Other
    assets:bank:DE00123  10.12345 USD
    equity:unclassified

";
    assert_eq!(
        String::from_utf8(bytes).expect("UTF-8"),
        format!("{debit}{debit}{credit}")
    );
}

/// ING can classify the transaction but leave the entry's `BkTxCd` empty.
#[test]
fn journal_from_camt_052_02() {
    let document = format!(
        "<Document xmlns='{}'><BkToCstmrAcctRpt>
        <GrpHdr><MsgId>01</MsgId><CreDtTm>2025-03-03T11:00:00Z</CreDtTm></GrpHdr>
        <Rpt><Id>1</Id><CreDtTm>2025-03-03T11:00:00Z</CreDtTm>
        <Acct><Id><IBAN>DE09000000000000000001</IBAN></Id></Acct>
        <Ntry><Amt Ccy='EUR'>12.30</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>BOOK</Sts>
        <BookgDt><Dt>2025-03-01</Dt></BookgDt><BkTxCd/>
        <NtryDtls><TxDtls><BkTxCd><Prtry><Cd>001</Cd></Prtry></BkTxCd>
        <RltdPties><Cdtr><Nm>Shop</Nm></Cdtr></RltdPties>
        </TxDtls></NtryDtls></Ntry></Rpt></BkToCstmrAcctRpt></Document>",
        NAMESPACE.replace(".08", ".02")
    );
    let batch = document.replace(
        "<TxDtls>",
        "<Btch><NbOfTxs>2</NbOfTxs></Btch><TxDtls>
        <AmtDtls><TxAmt><Amt Ccy='EUR'>7.30</Amt></TxAmt></AmtDtls>
        </TxDtls><TxDtls><AmtDtls><TxAmt><Amt Ccy='EUR'>5.00</Amt></TxAmt></AmtDtls>",
    );
    let (bytes, count) = render(vec![document.into_bytes()]).expect("read legacy report");
    assert_eq!(count, 1);
    let journal = String::from_utf8(bytes).expect("UTF-8");
    assert!(journal.starts_with("2025-03-01 Shop\n"));
    assert!(journal.contains("assets:bank:DE09000000000000000001  -12.30 EUR"));

    let (bytes, count) = render(vec![batch.into_bytes()]).expect("read legacy batch");
    assert_eq!(count, 1);
    let journal = String::from_utf8(bytes).expect("UTF-8");
    assert!(journal.contains("payment-amount: 7.30 EUR"));
    assert!(journal.contains("payment-amount: 5.00 EUR"));
}

/// Late errors must not produce an apparently complete journal.
#[test]
fn rejects_ambiguous_or_incomplete_history() {
    let mut broken = report(PURCHASE);
    broken.pop();
    for invalid in [
        broken,
        report(&PURCHASE.replace(
            "<BookgDt><DtTm>2025-03-01T23:59:00-03:00</DtTm></BookgDt>",
            "",
        )),
        report(&PURCHASE.replace("BOOK", "UNKN")),
        String::from_utf8(report(BATCH))
            .expect("UTF-8")
            .replace("DE00123", "DE00999")
            .into_bytes(),
    ] {
        assert!(render(vec![report(PURCHASE), invalid]).is_err());
    }
}

/// Checks that real hledger accepts the export without external declarations.
#[test]
#[ignore = "requires hledger"]
fn hledger_check() {
    let (journal, _) = render(vec![report(PURCHASE), report(BATCH)]).expect("journal");
    let mut check = Command::new("hledger")
        .args(["-f", "-", "check"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("start hledger");
    check
        .stdin
        .take()
        .expect("stdin")
        .write_all(&journal)
        .expect("send journal");
    assert!(check.wait().expect("wait for hledger").success());
}
