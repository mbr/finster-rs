//! Binds a completed payee verification to one original credit transfer.

use roxmltree::{Document, Node, ParsingOptions};

use super::REPORT;
use crate::{
    client::{Error, payments::transfers::document::TransferDocument},
    field::extensions::vop::result::{ResultCode, VerificationResult},
    segments::hi::Hivpp1,
};

/// Requires an exact payee match, without inferring payment acceptance.
pub(super) fn check(reply: &Hivpp1, document: TransferDocument<'_>) -> Result<(), Error> {
    if reply.disclosure.is_some() {
        return Err(Error::Unsupported("payee verification requires disclosure"));
    }
    if reply.vop_id.as_ref().is_none_or(Vec::is_empty)
        || reply.polling_id.is_some()
        || reply.wait_seconds.is_some()
    {
        return Err(Error::Protocol("incomplete payee verification"));
    }
    let original = document.parse()?;
    let init = child(original.root_element(), "CstmrCdtTrfInitn")?;
    let payment = child(init, "PmtInf")?;
    let tx = child(payment, "CdtTrfTxInf")?;
    match &reply.result {
        Some(VerificationResult::Single(single)) => {
            if single.code != ResultCode::Match
                || single.differing_name.is_some()
                || single.other_identifier.is_some()
                || single.reason.is_some()
                || single.iban.as_str() != iban(child(tx, "CdtrAcct")?)?
            {
                return Err(Error::Protocol("no exact payee match for creditor account"));
            }
            Ok(())
        }
        Some(VerificationResult::Report { descriptor, data }) if descriptor == REPORT => {
            check_report(data, init, payment, tx)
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
            let xml = parse_report(data).ok()?;
            let root = xml.root_element();
            if !root.has_tag_name((REPORT, "Document")) {
                return None;
            }
            let report = child(root, "CstmrPmtStsRpt").ok()?;
            let batch = child(report, "OrgnlPmtInfAndSts").ok()?;
            let tx = child(batch, "TxInfAndSts").ok()?;
            let status = text(child(tx, "TxSts").ok()?).ok()?;
            ResultCode::try_from(status.to_owned()).ok()
        }
        _ => None,
    }
}

/// Rejects malformed or ambiguous evidence without exposing payment data.
fn invalid() -> Error {
    Error::Protocol("invalid or ambiguous payee verification XML")
}

/// Finds a unique direct child, rejecting even foreign namesakes.
fn optional<'a, 'i>(parent: Node<'a, 'i>, name: &str) -> Result<Option<Node<'a, 'i>>, Error> {
    let mut fields = parent
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == name);
    let field = fields.next();
    if fields.next().is_some()
        || field.is_some_and(|n| n.tag_name().namespace() != parent.tag_name().namespace())
    {
        return Err(invalid());
    }
    Ok(field)
}

/// Requires one direct child in the parent's namespace.
fn child<'a, 'i>(parent: Node<'a, 'i>, name: &str) -> Result<Node<'a, 'i>, Error> {
    optional(parent, name)?.ok_or_else(invalid)
}

/// Reads an unmixed scalar without trimming identifiers or status codes.
fn text<'a>(node: Node<'a, '_>) -> Result<&'a str, Error> {
    if node.children().count() != 1 || node.attributes().next().is_some() {
        return Err(invalid());
    }
    node.text()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(invalid)
}

/// Reads the IBAN rather than an alternative account identifier.
fn iban<'a>(account: Node<'a, '_>) -> Result<&'a str, Error> {
    let id = child(account, "Id")?;
    if id.children().filter(Node::is_element).count() != 1 {
        return Err(invalid());
    }
    text(child(id, "IBAN")?)
}

/// Requires any aggregate status and counts to describe the same single match.
fn summary(node: Node<'_, '_>, status: &str) -> Result<(), Error> {
    if let Some(code) = optional(node, status)?
        && text(code)? != "RCVC"
    {
        return Err(invalid());
    }
    if let Some(count) = optional(node, "OrgnlNbOfTxs")?
        && text(count)?.parse::<u64>() != Ok(1)
    {
        return Err(invalid());
    }
    let mut seen = Vec::new();
    for detail in node
        .children()
        .filter(|n| n.has_tag_name((REPORT, "NbOfTxsPerSts")))
    {
        let code = text(child(detail, "DtldSts")?)?;
        let expected = match code {
            "RCVC" => 1,
            "RVMC" | "RVNM" | "RVNA" | "PDNG" => 0,
            _ => return Err(invalid()),
        };
        if seen.contains(&code)
            || text(child(detail, "DtldNbOfTxs")?)?.parse::<u64>() != Ok(expected)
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

/// Rejects misplaced results that direct-child lookups would otherwise ignore.
fn check_layout(root: Node<'_, '_>) -> Result<(), Error> {
    if !root.has_tag_name((REPORT, "Document"))
        || root.children().filter(Node::is_element).count() != 1
    {
        return Err(invalid());
    }
    for node in root.descendants().skip(1).filter(Node::is_element) {
        let parent = node.parent().ok_or_else(invalid)?.tag_name().name();
        let valid = match node.tag_name().name() {
            "Document" => false,
            "CstmrPmtStsRpt" => parent == "Document",
            "OrgnlGrpInfAndSts" | "OrgnlPmtInfAndSts" => parent == "CstmrPmtStsRpt",
            "OrgnlMsgId" | "OrgnlMsgNmId" | "GrpSts" => parent == "OrgnlGrpInfAndSts",
            "OrgnlPmtInfId" | "PmtInfSts" | "TxInfAndSts" => parent == "OrgnlPmtInfAndSts",
            "OrgnlEndToEndId" | "OrgnlInstrId" | "TxSts" | "OrgnlTxRef" => parent == "TxInfAndSts",
            "CdtrAcct" => parent == "OrgnlTxRef",
            "IBAN" => parent == "Id",
            "NbOfTxsPerSts" | "OrgnlNbOfTxs" => {
                matches!(parent, "OrgnlGrpInfAndSts" | "OrgnlPmtInfAndSts")
            }
            "DtldSts" | "DtldNbOfTxs" => parent == "NbOfTxsPerSts",
            // A group-level legend may explain the status codes. Never use
            // prose to establish a match or accept a conflicting reason code.
            "StsRsnInf" => {
                parent == "OrgnlGrpInfAndSts"
                    && node
                        .children()
                        .filter(Node::is_element)
                        .all(|n| n.has_tag_name((REPORT, "AddtlInf")) && text(n).is_ok())
            }
            "SplmtryData" => false,
            _ => true,
        };
        if !valid || node.tag_name().namespace() != Some(REPORT) {
            return Err(invalid());
        }
    }
    Ok(())
}

/// Parses a bounded UTF-8 report without DTD support.
fn parse_report(data: &[u8]) -> Result<Document<'_>, Error> {
    Document::parse_with_options(
        std::str::from_utf8(data).map_err(|_| invalid())?,
        ParsingOptions {
            nodes_limit: 500_000,
            ..Default::default()
        },
    )
    .map_err(|_| invalid())
}

/// Checks transaction-level evidence and all echoed original identifiers.
fn check_report(
    data: &[u8],
    init: Node<'_, '_>,
    payment: Node<'_, '_>,
    tx: Node<'_, '_>,
) -> Result<(), Error> {
    let xml = parse_report(data)?;
    let root = xml.root_element();
    check_layout(root)?;
    let report = child(root, "CstmrPmtStsRpt")?;
    let group = child(report, "OrgnlGrpInfAndSts")?;
    let batch = child(report, "OrgnlPmtInfAndSts")?;
    let result = child(batch, "TxInfAndSts")?;
    summary(group, "GrpSts")?;
    summary(batch, "PmtInfSts")?;
    let id = child(tx, "PmtId")?;
    if text(child(result, "TxSts")?)? != "RCVC"
        || text(child(group, "OrgnlMsgId")?)? != text(child(child(init, "GrpHdr")?, "MsgId")?)?
        || text(child(result, "OrgnlEndToEndId")?)? != text(child(id, "EndToEndId")?)?
    {
        return Err(Error::Protocol(
            "no exact payee match for original transfer",
        ));
    }
    let namespace = init.tag_name().namespace().ok_or_else(invalid)?;
    if let Some(name) = optional(group, "OrgnlMsgNmId")?
        && text(name)? != "pain.001"
        && namespace.rsplit(':').next() != Some(text(name)?)
    {
        return Err(invalid());
    }
    if let Some(original) = optional(batch, "OrgnlPmtInfId")?
        && text(original)? != text(child(payment, "PmtInfId")?)?
    {
        return Err(invalid());
    }
    if let Some(original) = optional(result, "OrgnlInstrId")?
        && text(original)? != text(child(id, "InstrId")?)?
    {
        return Err(invalid());
    }
    if let Some(reference) = optional(result, "OrgnlTxRef")?
        && let Some(account) = optional(reference, "CdtrAcct")?
        && iban(account)? != iban(child(tx, "CdtrAcct")?)?
    {
        return Err(invalid());
    }
    Ok(())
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
        <GrpHdr><MsgId>M1</MsgId><NbOfTxs>1</NbOfTxs></GrpHdr>
        <PmtInf><PmtInfId>P1</PmtInfId><DbtrAcct><Id><IBAN>DE123</IBAN></Id></DbtrAcct>
          <CdtTrfTxInf>
            <PmtId><InstrId>I1</InstrId><EndToEndId>E1</EndToEndId></PmtId>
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
        assert_eq!(
            review_status(&report(
                &xml.replace("</TxSts>", "</TxSts><TxSts>RCVC</TxSts>")
            )),
            None
        );
    }

    /// Both representations require an exact match to the sole transfer.
    #[test]
    fn binds_results_to_the_original_creditor() {
        let doc = original(TRANSFER);
        let mut matched = single("DE456", ResultCode::Match);
        check(&matched, doc).expect("creditor matched");
        check(&report(XML), doc).expect("transaction matched");
        assert!(check(&single("DE123", ResultCode::Match), doc).is_err());
        for code in [
            ResultCode::CloseMatch,
            ResultCode::NoMatch,
            ResultCode::NotApplicable,
            ResultCode::Pending,
        ] {
            assert!(check(&single("DE456", code), doc).is_err());
        }
        let ambiguous = TRANSFER.replace("</CdtTrfTxInf>", "</CdtTrfTxInf><CdtTrfTxInf/>");
        assert!(check(&matched, original(&ambiguous)).is_err());
        assert!(check(&report(XML), original(&ambiguous)).is_err());
        if let Some(VerificationResult::Single(result)) = &mut matched.result {
            result.other_identifier = Some("LEI".into());
        }
        assert!(check(&matched, doc).is_err());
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
            .replace("<GrpSts>RCVC</GrpSts>", "<StsRsnInf><AddtlInf>Legend</AddtlInf></StsRsnInf>")
            .replace("</NbOfTxsPerSts>", concat!("</NbOfTxsPerSts>",
                "<NbOfTxsPerSts><DtldNbOfTxs>0</DtldNbOfTxs><DtldSts>RVMC</DtldSts></NbOfTxsPerSts>",
                "<NbOfTxsPerSts><DtldNbOfTxs>0</DtldNbOfTxs><DtldSts>RVNA</DtldSts></NbOfTxsPerSts>"));
        let doc = original(TRANSFER);
        check(&report(&report_xml), doc).expect("one match, no deviations");
        for (from, to) in [
            ("RVNA", "RVMC"),
            ("<DtldNbOfTxs>0", "<DtldNbOfTxs>1"),
            ("pain.001", "pain.008"),
            ("<AddtlInf>Legend</AddtlInf>", "<Rsn><Cd>RVNM</Cd></Rsn>"),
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
        ] {
            let changed = XML.replace(from, to);
            assert!(
                check(&report(&changed), original(TRANSFER)).is_err(),
                "{from} -> {to}"
            );
        }
    }
}
