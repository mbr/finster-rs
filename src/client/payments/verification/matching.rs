//! Binds a completed payee verification to one original credit transfer.

use buchfink::{
    pain001,
    pain002::{AccountId, Method, Original, PaymentAmount, Record, Summary},
};
use rust_decimal::Decimal;

use super::REPORT;
use crate::{
    client::{
        Error,
        payments::{reports, transfers::document::TransferDocument},
    },
    field::extensions::vop::result::{ResultCode, VerificationResult},
    segments::hi::Hivpp1,
};

/// Requires an exact payee match and returns the bank's ordered group notices.
/// Neither a match nor the notices indicate payment acceptance.
pub(super) fn check(reply: &Hivpp1, document: TransferDocument<'_>) -> Result<Vec<String>, Error> {
    if reply.disclosure.is_some() {
        return Err(Error::Unsupported("payee verification requires disclosure"));
    }
    if reply.vop_id.as_ref().is_none_or(Vec::is_empty)
        || reply.polling_id.is_some()
        || reply.wait_seconds.is_some()
    {
        return Err(Error::Protocol("incomplete payee verification"));
    }
    let (header, payment) = document.parse()?;
    let [tx] = payment.transactions.as_slice() else {
        return Err(invalid());
    };
    match &reply.result {
        Some(VerificationResult::Single(single)) => {
            if single.code != ResultCode::Match
                || single.differing_name.is_some()
                || single.other_identifier.is_some()
                || single.reason.is_some()
                || tx.creditor_account.as_ref().and_then(|a| a.iban()) != Some(single.iban.as_str())
            {
                return Err(Error::Protocol("no exact payee match for creditor account"));
            }
            Ok(Vec::new())
        }
        Some(VerificationResult::Report { descriptor, data }) if descriptor == REPORT => {
            check_report(
                data,
                document.descriptor(),
                &header.message_id,
                &payment,
                tx,
            )
        }
        _ => Err(Error::Protocol(
            "missing or unsupported payee verification result",
        )),
    }
}

/// Extracts a single reported status for display only, never for authorization.
pub(super) fn review_status(result: &Hivpp1) -> Option<ResultCode> {
    match result.result.as_ref()? {
        VerificationResult::Single(single) => Some(single.code),
        VerificationResult::Report { descriptor, data } if descriptor == REPORT => {
            let (_, batch) = single_report(data).ok()?;
            let [tx] = batch.transactions.as_slice() else {
                return None;
            };
            ResultCode::try_from(tx.status.clone()?).ok()
        }
        _ => None,
    }
}

/// Rejects malformed or ambiguous evidence without exposing payment data.
fn invalid() -> Error {
    Error::Protocol("invalid or ambiguous payee verification XML")
}

/// Requires one payment group and checks the entire trailer, including EOF.
fn single_report(data: &[u8]) -> Result<(Original, Record), Error> {
    let mut reader = reports::reader(REPORT, data)?;
    let batch = reader
        .records()
        .next()
        .ok_or_else(invalid)?
        .map_err(reports::invalid_report)?;
    if reader.records().next().is_some() {
        return Err(invalid());
    }
    Ok((reader.header().original.clone(), batch))
}

/// Requires any aggregate status and counts to describe the same single match.
fn summary(summary: &Summary, amount: Decimal) -> Result<(), Error> {
    if summary.status.as_deref().is_some_and(|s| s != "RCVC")
        || summary.transaction_count.is_some_and(|n| n != 1)
        || summary.control_sum.is_some_and(|sum| sum != amount)
    {
        return Err(invalid());
    }
    let mut seen = Vec::new();
    for detail in &summary.by_status {
        // VOP uses PNDG in report examples and PDNG in the code table.
        let code = match detail.status.as_str() {
            "PNDG" => "PDNG",
            code @ ("RCVC" | "RVMC" | "RVNM" | "RVNA" | "PDNG") => code,
            _ => return Err(invalid()),
        };
        let matched = code == "RCVC";
        let expected_sum = if matched { amount } else { Decimal::ZERO };
        if seen.contains(&code)
            || detail.count != u64::from(matched)
            || detail.control_sum.is_some_and(|sum| sum != expected_sum)
        {
            return Err(invalid());
        }
        seen.push(code);
    }
    if !seen.is_empty() && !seen.contains(&"RCVC") {
        return Err(invalid());
    }
    Ok(())
}

/// Checks transaction-level evidence and all echoed original identifiers.
fn check_report(
    data: &[u8],
    descriptor: &str,
    message_id: &str,
    payment: &pain001::Record,
    tx: &pain001::Transaction,
) -> Result<Vec<String>, Error> {
    let (group, batch) = single_report(data)?;
    let [result] = batch.transactions.as_slice() else {
        return Err(invalid());
    };
    summary(&group.summary, tx.amount.value)?;
    summary(&batch.summary, tx.amount.value)?;
    if result.status.as_deref() != Some("RCVC")
        || group.message_id != message_id
        || result.end_to_end_id.as_ref() != Some(&tx.end_to_end_id)
    {
        return Err(Error::Protocol(
            "no exact payee match for original transfer",
        ));
    }
    if group
        .message_name
        .as_deref()
        .is_some_and(|name| name != "pain.001" && descriptor.rsplit(':').next() != Some(name))
        || batch
            .payment_id
            .as_deref()
            .is_some_and(|id| id != payment.payment_id)
        || result
            .instruction_id
            .as_ref()
            .is_some_and(|id| Some(id) != tx.instruction_id.as_ref())
        || result
            .uetr
            .as_ref()
            .is_some_and(|id| Some(id) != tx.uetr.as_ref())
    {
        return Err(invalid());
    }
    if let Some(original) = &result.original {
        if original.method.is_some_and(|method| method != Method::Transfer)
            || original.amount.is_some_and(|value| !matches!(value,
                PaymentAmount::Instructed(amount) if amount.currency == tx.amount.currency && amount.value == tx.amount.value)) {
            return Err(invalid());
        }
        for (echo, expected) in [
            (&original.debtor_account, Some(&payment.debtor_account)),
            (&original.creditor_account, tx.creditor_account.as_ref()),
        ] {
            if let Some(account) = echo
                && !matches!(&account.id, AccountId::Iban(iban) if expected.and_then(|a| a.iban()) == Some(iban.as_str()))
            {
                return Err(invalid());
            }
        }
    }
    if !batch.summary.reasons.is_empty() || !result.reasons.is_empty() {
        return Err(invalid());
    }
    let mut notices = Vec::new();
    for reason in group.summary.reasons {
        if reason.originator.is_some() || reason.code.is_some() {
            return Err(invalid());
        }
        notices.extend(reason.additional_information);
    }
    Ok(notices)
}

#[cfg(test)]
mod tests {
    //! Exercises finality and correlation for both result representations.

    use super::{REPORT, check, review_status};
    use crate::{
        client::payments::transfers::document::TransferDocument,
        field::extensions::vop::result::{ResultCode, SingleResult, VerificationResult},
        segments::hi::Hivpp1,
    };

    /// Original identifiers and distinct debtor and creditor accounts.
    const TRANSFER: &str = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.09">
      <CstmrCdtTrfInitn>
        <GrpHdr><MsgId>M1</MsgId><CreDtTm>2025-03-01T10:00:00Z</CreDtTm>
          <NbOfTxs>1</NbOfTxs><InitgPty><Nm>Sender</Nm></InitgPty></GrpHdr>
        <PmtInf><PmtInfId>P1</PmtInfId><PmtMtd>TRF</PmtMtd>
          <ReqdExctnDt><Dt>2025-03-03</Dt></ReqdExctnDt><Dbtr><Nm>Sender</Nm></Dbtr>
          <DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct>
          <DbtrAgt><FinInstnId><BICFI>TESTDEFF</BICFI></FinInstnId></DbtrAgt>
          <CdtTrfTxInf>
            <PmtId><InstrId>I1</InstrId><EndToEndId>E1</EndToEndId></PmtId>
            <Amt><InstdAmt Ccy="EUR">1.00</InstdAmt></Amt>
            <CdtrAcct><Id><IBAN>DE456</IBAN></Id></CdtrAcct>
          </CdtTrfTxInf>
        </PmtInf>
      </CstmrCdtTrfInitn>
    </Document>"#;

    /// Correlated report, including optional aggregate and account evidence.
    const XML: &str = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.002.001.10">
      <CstmrPmtStsRpt>
        <OrgnlGrpInfAndSts>
          <OrgnlMsgId>M1</OrgnlMsgId><OrgnlMsgNmId>pain.001.001.09</OrgnlMsgNmId>
          <OrgnlNbOfTxs>1</OrgnlNbOfTxs><GrpSts>RCVC</GrpSts>
          <NbOfTxsPerSts><DtldNbOfTxs>1</DtldNbOfTxs><DtldSts>RCVC</DtldSts></NbOfTxsPerSts>
        </OrgnlGrpInfAndSts>
        <OrgnlPmtInfAndSts>
          <OrgnlPmtInfId>P1</OrgnlPmtInfId><PmtInfSts>RCVC</PmtInfSts>
          <TxInfAndSts>
            <OrgnlInstrId>I1</OrgnlInstrId><OrgnlEndToEndId>E1</OrgnlEndToEndId>
            <TxSts>RCVC</TxSts>
            <OrgnlTxRef><CdtrAcct><Id><IBAN>DE456</IBAN></Id></CdtrAcct></OrgnlTxRef>
          </TxInfAndSts>
        </OrgnlPmtInfAndSts>
      </CstmrPmtStsRpt>
    </Document>"#;

    /// Supplies a transfer with a checked XML envelope.
    fn original(xml: &str) -> TransferDocument<'_> {
        TransferDocument::new(
            "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09",
            xml.as_bytes(),
        )
        .expect("transfer envelope")
    }

    /// Builds a final single result for the specified account and status.
    fn single(iban: &str, code: ResultCode) -> Hivpp1 {
        Hivpp1 {
            vop_id: Some(vec![1]),
            result: Some(VerificationResult::Single(SingleResult {
                iban: iban.parse().expect("test IBAN"),
                iban_details: None,
                differing_name: None,
                other_identifier: None,
                code,
                reason: None,
            })),
            ..Default::default()
        }
    }

    /// Wraps a report in a final delivery.
    fn report(xml: &str) -> Hivpp1 {
        Hivpp1 {
            vop_id: Some(vec![1]),
            result: Some(VerificationResult::Report {
                descriptor: REPORT.into(),
                data: xml.as_bytes().to_vec(),
            }),
            ..Default::default()
        }
    }

    /// Shows a failed check without trusting it as evidence for approval.
    #[test]
    fn displays_bank_reported_status() {
        let xml = XML.replace("RCVC", "RVNA");
        let reply = report(&xml);
        assert_eq!(review_status(&reply), Some(ResultCode::NotApplicable));
        assert!(check(&reply, original(TRANSFER)).is_err());
        for malformed in [
            xml.replace("</TxSts>", "</TxSts><TxSts>RCVC</TxSts>"),
            xml + "<extra/>",
        ] {
            assert_eq!(review_status(&report(&malformed)), None);
        }
    }

    /// Both representations require an exact match to the sole transfer.
    #[test]
    fn binds_results_to_the_original_creditor() {
        let doc = original(TRANSFER);
        let mut matched = single("DE456", ResultCode::Match);
        assert!(check(&matched, doc).expect("creditor matched").is_empty());
        assert!(
            check(&report(XML), doc)
                .expect("transaction matched")
                .is_empty()
        );
        assert!(check(&single("DE123", ResultCode::Match), doc).is_err());
        for code in [
            ResultCode::CloseMatch,
            ResultCode::NoMatch,
            ResultCode::NotApplicable,
            ResultCode::Pending,
        ] {
            assert!(check(&single("DE456", code), doc).is_err());
        }
        let ambiguous = TRANSFER.replace("<NbOfTxs>1", "<NbOfTxs>2").replace(
            "</PmtInf>",
            r#"<CdtTrfTxInf><PmtId><EndToEndId>E2</EndToEndId></PmtId>
               <Amt><InstdAmt Ccy="EUR">2.00</InstdAmt></Amt></CdtTrfTxInf></PmtInf>"#,
        );
        assert!(check(&matched, original(&ambiguous)).is_err());
        assert!(check(&report(XML), original(&ambiguous)).is_err());
        if let Some(VerificationResult::Single(result)) = &mut matched.result {
            result.other_identifier = Some("LEI".into());
        }
        assert!(check(&matched, doc).is_err());
    }

    /// All amounts and accounts echoed by the bank must describe this order.
    #[test]
    fn checks_optional_payment_evidence() {
        let doc = original(TRANSFER);
        let valid = XML.replace("<GrpSts>", "<OrgnlCtrlSum>1</OrgnlCtrlSum><GrpSts>")
            .replace("</NbOfTxsPerSts>", "<DtldCtrlSum>1</DtldCtrlSum></NbOfTxsPerSts><NbOfTxsPerSts><DtldNbOfTxs>0</DtldNbOfTxs><DtldSts>PNDG</DtldSts></NbOfTxsPerSts>")
            .replace("<OrgnlTxRef>", r#"<OrgnlTxRef><Amt><InstdAmt Ccy="EUR">1.00</InstdAmt></Amt><PmtMtd>TRF</PmtMtd><DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct>"#);
        assert!(check(&report(&valid), doc).is_ok());
        for (from, to) in [
            ("EUR", "USD"),
            ("1.00", "1.01"),
            ("TRF", "DD"),
            ("DE123", "DE456"),
            ("<OrgnlCtrlSum>1", "<OrgnlCtrlSum>2"),
            ("<DtldCtrlSum>1", "<DtldCtrlSum>0"),
            ("<DtldNbOfTxs>0", "<DtldNbOfTxs>1"),
        ] {
            assert!(check(&report(&valid.replace(from, to)), doc).is_err());
        }
    }

    /// A match alone cannot override continuation or disclosure requirements.
    #[test]
    fn requires_a_complete_unconditional_delivery() {
        let reply = report(XML);
        for invalid in [
            Hivpp1 {
                disclosure: Some("notice".into()),
                ..reply.clone()
            },
            Hivpp1 {
                polling_id: Some(vec![2]),
                ..reply.clone()
            },
            Hivpp1 {
                wait_seconds: Some(0),
                ..reply.clone()
            },
            Hivpp1 {
                vop_id: None,
                ..reply.clone()
            },
            Hivpp1 {
                vop_id: Some(vec![]),
                ..reply.clone()
            },
            Hivpp1 {
                result: None,
                ..reply
            },
        ] {
            assert!(check(&invalid, original(TRANSFER)).is_err());
        }
    }

    /// A bank may include zero counts for each of the other outcomes.
    #[test]
    fn complete_distribution_with_group_legend() {
        let report_xml = XML.replace("pain.001.001.09", "pain.001")
            .replace("<GrpSts>RCVC</GrpSts>", concat!(
                "<StsRsnInf><AddtlInf> Legend </AddtlInf><AddtlInf>A &amp; B</AddtlInf></StsRsnInf>",
                "<StsRsnInf><AddtlInf> Legend </AddtlInf></StsRsnInf>"))
            .replace("</NbOfTxsPerSts>", concat!("</NbOfTxsPerSts>",
                "<NbOfTxsPerSts><DtldNbOfTxs>0</DtldNbOfTxs><DtldSts>RVMC</DtldSts></NbOfTxsPerSts>",
                "<NbOfTxsPerSts><DtldNbOfTxs>0</DtldNbOfTxs><DtldSts>RVNA</DtldSts></NbOfTxsPerSts>"));
        let doc = original(TRANSFER);
        let notices = check(&report(&report_xml), doc).expect("one match, no deviations");
        assert_eq!(notices, [" Legend ", "A & B", " Legend "]);
        for (from, to) in [
            ("RVNA", "RVMC"),
            ("<DtldNbOfTxs>0", "<DtldNbOfTxs>1"),
            ("pain.001", "pain.008"),
            ("<AddtlInf> Legend </AddtlInf>", "<Rsn><Cd>RVNM</Cd></Rsn>"),
            ("<StsRsnInf>", "<StsRsnInf><Orgtr><Nm>Bank</Nm></Orgtr>"),
            ("<TxSts>RCVC", "<TxSts>RVMC"),
        ] {
            assert!(check(&report(&report_xml.replace(from, to)), doc).is_err());
        }
    }

    /// Aggregate matches cannot stand in for a unique matching transaction.
    #[test]
    fn rejects_conflicts_and_ambiguous_reports() {
        for (from, to) in [
            (REPORT, "urn:other"),
            ("M1", "M2"),
            ("P1", "P2"),
            ("I1", "I2"),
            ("E1", "E2"),
            ("DE456", "DE123"),
            ("<OrgnlMsgId>M1</OrgnlMsgId>", ""),
            ("<OrgnlEndToEndId>E1</OrgnlEndToEndId>", ""),
            ("<TxSts>RCVC</TxSts>", ""),
            ("<TxSts>RCVC", "<TxSts>RVMC"),
            ("<GrpSts>RCVC", "<GrpSts>PART"),
            ("<PmtInfSts>RCVC", "<PmtInfSts>RJCT"),
            ("<DtldSts>RCVC", "<DtldSts>PNDG"),
            ("<DtldNbOfTxs>1", "<DtldNbOfTxs>2"),
            (
                "<TxSts>",
                "<OrgnlUETR>00000000-0000-4000-8000-000000000000</OrgnlUETR><TxSts>",
            ),
            ("<TxSts>", "<TxSts xmlns='other'>"),
            ("</TxSts>", "</TxSts><TxSts xmlns='other'>RVNM</TxSts>"),
            ("</TxSts>", "<!--split-->RVNM</TxSts>"),
            ("</TxSts>", "</TxSts><TxSts>RCVC</TxSts>"),
            ("</TxInfAndSts>", "</TxInfAndSts><TxInfAndSts/>"),
            (
                "</OrgnlPmtInfAndSts>",
                "</OrgnlPmtInfAndSts><OrgnlPmtInfAndSts/>",
            ),
            ("</CstmrPmtStsRpt>", "<TxSts>RVNM</TxSts></CstmrPmtStsRpt>"),
            ("</IBAN>", "</IBAN><Othr><Id>DE123</Id></Othr>"),
            ("<IBAN>DE456</IBAN>", "<Othr><Id>DE456</Id></Othr>"),
            (
                "<OrgnlTxRef>",
                "<OrgnlTxRef><Cdtr><Pty><Id><IBAN>DE123</IBAN></Id></Pty></Cdtr>",
            ),
            (
                "</PmtInfSts>",
                "</PmtInfSts><StsRsnInf><AddtlInf>Notice</AddtlInf></StsRsnInf>",
            ),
            (
                "</TxSts>",
                "</TxSts><StsRsnInf><AddtlInf>Notice</AddtlInf></StsRsnInf>",
            ),
            (
                "<OrgnlTxRef>",
                "<OrgnlTxRef><RmtInf><AddtlInf>Notice</AddtlInf></RmtInf>",
            ),
            (
                "<OrgnlTxRef>",
                "<OrgnlTxRef><RmtInf><TxSts>RVNM</TxSts></RmtInf>",
            ),
            (
                "<OrgnlTxRef>",
                "<OrgnlTxRef><Cdtr><Pty><SplmtryData/></Pty></Cdtr>",
            ),
            (
                "<OrgnlTxRef>",
                "<OrgnlTxRef><Cdtr><Pty><CdtrAcct/></Pty></Cdtr>",
            ),
        ] {
            let changed = XML.replace(from, to);
            assert!(
                check(&report(&changed), original(TRANSFER)).is_err(),
                "{from} -> {to}"
            );
        }
    }
}
