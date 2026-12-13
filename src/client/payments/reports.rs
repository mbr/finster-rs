//! SEPA status reports for a bank-assigned payment order ID.

use std::fmt;

use buchfink::pain002::{self, Reader, Version};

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

/// A bank-issued `pain.002` report, including each payment group's statuses.
#[derive(Clone, Eq, PartialEq)]
pub struct TransferStatusReport {
    /// Layout verified against the bank's descriptor.
    pub version: Version,
    /// Original unmodified report.
    pub document: Vec<u8>,
    /// Reporting message and status of the original submission.
    pub header: pain002::Header,
    /// Payment groups in document order. Empty for a group-only report.
    pub groups: Vec<pain002::Record>,
}

impl fmt::Debug for TransferStatusReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransferStatusReport")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

/// Keeps report contents out of protocol diagnostics.
pub(super) fn invalid_report(_: pain002::Error) -> Error {
    Error::Protocol("invalid payment status XML")
}

/// Checks the FinTS descriptor against the bounded UTF-8 report. Callers must
/// consume all groups to check for errors in later groups or the trailer.
pub(super) fn reader<'a>(format: &str, document: &'a [u8]) -> Result<Reader<&'a [u8]>, Error> {
    let reader = Reader::new(document).map_err(invalid_report)?;
    if reader.version().namespace() != format {
        return Err(Error::Protocol("payment status descriptor mismatch"));
    }
    Ok(reader)
}

/// Projects the typed statuses while retaining the exact bank-issued bytes.
fn report(format: String, document: Vec<u8>) -> Result<TransferStatusReport, Error> {
    let mut reader = reader(&format, &document)?;
    let version = reader.version();
    let header = reader.header().clone();
    let groups = reader
        .records()
        .collect::<Result<_, _>>()
        .map_err(invalid_report)?;
    Ok(TransferStatusReport {
        version,
        document,
        header,
        groups,
    })
}

/// Restricts negotiation to implemented ISO report namespaces.
pub(super) fn report_format(format: &str) -> bool {
    format.parse::<Version>().is_ok()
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
    use super::{Version, report};

    /// Preserves the bank's bytes and rejects competing results and bad trailers.
    #[test]
    fn projects_only_statuses_from_negotiated_schema_and_path() {
        let format = Version::V10.namespace();
        let xml = format!(
            r#"<Document xmlns="{format}"><CstmrPmtStsRpt>
            <OrgnlGrpInfAndSts><OrgnlMsgId>M1</OrgnlMsgId><GrpSts>PART</GrpSts></OrgnlGrpInfAndSts>
            <OrgnlPmtInfAndSts><TxInfAndSts><OrgnlEndToEndId>T1</OrgnlEndToEndId>
              <TxSts>RJCT</TxSts></TxInfAndSts></OrgnlPmtInfAndSts>
            </CstmrPmtStsRpt></Document>"#
        );
        let parsed = report(format.into(), xml.as_bytes().to_vec()).expect("report");
        assert_eq!(parsed.document, xml.as_bytes());
        assert_eq!(parsed.groups.len(), 1);
        assert_eq!(
            parsed.groups[0].transactions[0].status.as_deref(),
            Some("RJCT")
        );
        let debug = format!("{parsed:?}");
        assert!(!debug.contains("T1") && !debug.contains("RJCT"));
        assert_eq!(
            parsed.header.original.summary.status.as_deref(),
            Some("PART")
        );
        assert!(report(Version::V03.namespace().into(), xml.as_bytes().to_vec()).is_err());
        let foreign = xml.replace("</TxSts>", "</TxSts><TxSts xmlns='other'>ACCP</TxSts>");
        assert!(report(format.into(), foreign.into_bytes()).is_err());
        assert!(report(format.into(), (xml + "<extra/>").into_bytes()).is_err());
    }
}
