//! SEPA status reports for a bank-assigned payment order ID.

use roxmltree::{Document, Node, ParsingOptions};

use super::Pages;
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    field::schema::layouts::{KontoverbindungInternationalV1, UnterstuetzteSepaPainMessagesV1},
    segments::{
        hi::{Hissr1, Hissrs1},
        hk::Hkssr1,
    },
    transport::Transport,
};

/// A bank-issued pain.002 report and selected status fields from it.
#[derive(Clone, Eq, PartialEq)]
pub struct TransferStatusReport {
    /// Bank-advertised XML namespace.
    pub format: String,
    /// Original report, including reasons and fields not projected here.
    pub document: Vec<u8>,
    /// Original message ID to which this report applies.
    pub original_message_id: String,
    /// Status for the group, when reported.
    pub group_status: Option<String>,
    /// Individual transaction statuses, in document order.
    pub transactions: Vec<TransactionStatus>,
}

/// Individual payment status in the bank's report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionStatus {
    /// Original end-to-end ID, when included by the bank.
    pub end_to_end_id: Option<String>,
    /// ISO transaction status, not an inference from FinTS feedback.
    pub status: Option<String>,
}

/// Reads an immediate child in the same schema, rejecting ambiguous siblings.
fn child<'a, 'b>(parent: Node<'a, 'b>, name: &str) -> Result<Option<Node<'a, 'b>>, Error> {
    let mut matching = parent.children().filter(|n| {
        n.is_element()
            && n.tag_name().namespace() == parent.tag_name().namespace()
            && n.tag_name().name() == name
    });
    let first = matching.next();
    if matching.next().is_some() {
        return Err(Error::Protocol("duplicate field in payment status report"));
    }
    Ok(first)
}

/// Reads a simple XML value without accepting nested markup as text.
fn value(node: Node<'_, '_>, name: &str) -> Result<Option<String>, Error> {
    child(node, name)?
        .map(|n| {
            if n.children().any(|c| c.is_element()) {
                return Err(Error::Protocol("nested payment status value"));
            }
            n.text()
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .ok_or(Error::Protocol("empty payment status value"))
        })
        .transpose()
}

/// Decodes the supported report envelope; retains unprojected XML losslessly.
fn report(format: String, document: Vec<u8>) -> Result<TransferStatusReport, Error> {
    let text = std::str::from_utf8(&document)
        .map_err(|_| Error::Protocol("payment status report is not UTF-8"))?;
    let xml = Document::parse_with_options(
        text,
        ParsingOptions {
            nodes_limit: 500_000,
            ..Default::default()
        },
    )
    .map_err(|_| Error::Protocol("invalid payment status XML"))?;
    let root = xml.root_element();
    if !root.has_tag_name((format.as_str(), "Document")) {
        return Err(Error::Protocol("payment status descriptor mismatch"));
    }
    let status = child(root, "CstmrPmtStsRpt")?
        .ok_or(Error::Protocol("missing customer payment status report"))?;
    let group = child(status, "OrgnlGrpInfAndSts")?
        .ok_or(Error::Protocol("missing original group information"))?;
    let original_message_id =
        value(group, "OrgnlMsgId")?.ok_or(Error::Protocol("missing original message ID"))?;
    let group_status = value(group, "GrpSts")?;
    let mut transactions = Vec::new();
    for batch in status
        .children()
        .filter(|n| n.has_tag_name((format.as_str(), "OrgnlPmtInfAndSts")))
    {
        for tx in batch
            .children()
            .filter(|n| n.has_tag_name((format.as_str(), "TxInfAndSts")))
        {
            transactions.push(TransactionStatus {
                end_to_end_id: value(tx, "OrgnlEndToEndId")?,
                status: value(tx, "TxSts")?,
            });
        }
    }
    Ok(TransferStatusReport {
        format,
        document,
        original_message_id,
        group_status,
        transactions,
    })
}

/// Restricts negotiation to supported ISO report envelopes.
fn report_format(format: &str) -> bool {
    matches!(
        format.strip_prefix("urn:iso:std:iso:20022:tech:xsd:"),
        Some("pain.002.001.03" | "pain.002.003.03" | "pain.002.001.10")
    )
}

impl<T: Transport> Client<T> {
    /// Retrieves the status reports for one bank order, following all continuation points.
    pub fn transfer_status_reports(
        &mut self,
        account: &AccountId,
        order_id: &str,
    ) -> Operation<impl Future<Output = Result<Vec<TransferStatusReport>, Error>>> {
        self.steps.clone().run(async move {
            if order_id.is_empty() || order_id.chars().count() > 99 {
                return Err(Error::Protocol("invalid payment order identifier"));
            }
            let caps = self.capabilities();
            caps.negotiate(account, "HKSSR", "HISSRS", &[1])?;
            let p = caps
                .parameter("HISSRS", 1)
                .ok_or(Error::Unsupported("missing status report parameters"))?
                .decode_as::<Hissrs1>()
                .map_err(Error::Decode)?
                .parameter_sepastatusreport;
            let mut formats = if p.unterstuetzte_sepadatenformate.is_empty() {
                self.pain_formats()?
            } else {
                p.unterstuetzte_sepadatenformate
            };
            formats.retain(|d| report_format(d));
            if formats.is_empty() {
                return Err(Error::Unsupported(
                    "no supported payment status report format",
                ));
            }
            let account = self.payment_account(account).await?;
            let mut cursor = None;
            let mut pages = Pages::default();
            let mut reports = Vec::new();
            loop {
                let response = self
                    .exchange(Hkssr1 {
                        auftragsidentifikation: order_id.to_owned(),
                        kontoverbindung_international: KontoverbindungInternationalV1 {
                            iban: account.iban.clone(),
                            bic: account.bic.clone(),
                            konto_depotnummer: None,
                            unterkontomerkmal: None,
                            kreditinstitutskennung: None,
                        },
                        von_datum: None,
                        bis_datum: None,
                        unterstuetzte_sepa_pain_messages: UnterstuetzteSepaPainMessagesV1 {
                            sepa_descriptor: formats.clone(),
                        },
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: cursor,
                    })
                    .await?;
                cursor = pages.next(&response)?;
                let empty = response.codes.iter().any(|c| c.message.code() == "3010");
                if response
                    .codes
                    .iter()
                    .any(|c| !matches!(c.message.code(), "0020" | "3010" | "3040"))
                    || response.data.is_empty() != empty
                    || (empty && cursor.is_some())
                {
                    return Err(Error::Protocol("inconsistent status report page"));
                }
                for seg in response.data {
                    let row = seg.decode_as::<Hissr1>().map_err(Error::Decode)?;
                    if row.kontoverbindung_international.iban != account.iban
                        || row
                            .kontoverbindung_international
                            .bic
                            .as_ref()
                            .is_some_and(|b| Some(b) != account.bic.as_ref())
                        || row
                            .auftragsidentifikation
                            .as_deref()
                            .is_some_and(|id| id != order_id)
                        || !formats.contains(&row.sepa_descriptor)
                    {
                        return Err(Error::Protocol("unrequested transfer status report"));
                    }
                    reports.push(report(row.sepa_descriptor, row.sepa_pain_message)?);
                }
                if cursor.is_none() {
                    return Ok(reports);
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::report;

    #[test]
    fn projects_only_statuses_from_negotiated_schema_and_path() {
        let xml=br#"<Document xmlns="urn:test"><CstmrPmtStsRpt><OrgnlGrpInfAndSts><OrgnlMsgId>M1</OrgnlMsgId><GrpSts>PART</GrpSts></OrgnlGrpInfAndSts><OrgnlPmtInfAndSts><TxInfAndSts><OrgnlEndToEndId>T1</OrgnlEndToEndId><TxSts>RJCT</TxSts><TxSts xmlns="extension">ACCP</TxSts></TxInfAndSts></OrgnlPmtInfAndSts></CstmrPmtStsRpt></Document>"#;
        let parsed = report("urn:test".into(), xml.to_vec()).expect("report");
        assert_eq!(parsed.transactions.len(), 1);
        assert_eq!(parsed.transactions[0].status.as_deref(), Some("RJCT"));
        assert_eq!(parsed.group_status.as_deref(), Some("PART"));
        assert!(report("wrong".into(), xml.to_vec()).is_err());
    }
}
