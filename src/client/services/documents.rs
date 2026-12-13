//! Exchanges financial documents and their processing reports.

use std::collections::HashSet;

use jiff::civil::{Date, Time};

use super::{check_unpaged, next_page, records};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::{ResponseCode, ResponseSegments, Severity},
    field::{
        NationalAccount,
        schema::layouts::{FormatinformationV2, ZeitstempelV1},
    },
    segments::{
        SegmentPayload,
        hi::{Hifda3, Hifdas3, Hifdb3, Hifdbs3, Hifdl3, Hifdls3, Hifds3, Hifdss3},
        hk::{Hkfda3, Hkfdb3, Hkfdl3, Hkfds3},
    },
    transport::Transport,
};

/// Identifies a format and its specific revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentFormat {
    /// FinTS format type (1 for SWIFT, 9 for a bilateral format).
    pub kind: String,
    /// Format designation, such as a SWIFT message type.
    pub name: String,
    /// Format revision.
    pub version: String,
}

impl DocumentFormat {
    /// Matches all three components of a coded BPD format without ambiguity.
    fn advertised_by(&self, offers: &[String]) -> bool {
        offers.iter().any(|offer| {
            offer.split(';').eq([
                self.kind.as_str(),
                self.name.as_str(),
                self.version.as_str(),
            ])
        })
    }
}

impl From<&DocumentFormat> for FormatinformationV2 {
    fn from(value: &DocumentFormat) -> Self {
        Self {
            formattyp: value.kind.clone(),
            formatbezeichnung: value.name.clone(),
            formatversion: value.version.clone(),
        }
    }
}

impl From<FormatinformationV2> for DocumentFormat {
    fn from(value: FormatinformationV2) -> Self {
        Self {
            kind: value.formattyp,
            name: value.formatbezeichnung,
            version: value.formatversion,
        }
    }
}

/// A document's reference date and optional time in bank local time.
pub type DocumentTimestamp = (Date, Option<Time>);

/// Preserves a reference date even when the time is absent.
fn timestamp(value: ZeitstempelV1) -> DocumentTimestamp {
    (value.datum, value.uhrzeit)
}

/// Narrows the list of documents available for retrieval.
#[derive(Clone, Debug, Default)]
pub struct DocumentFilter {
    /// Earliest date to include.
    pub from: Option<Date>,
    /// Latest date to include.
    pub through: Option<Date>,
    /// Document category as named by the bank.
    pub category: Option<String>,
    /// Format selector, permitted only for the Finanzdatenformat category.
    pub format: Option<DocumentFormat>,
    /// Per-page maximum when allowed by the bank's list parameters.
    pub page_size: Option<u16>,
}

/// Identifies a downloadable document without fetching its contents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentEntry {
    /// Identifier used to retrieve the document.
    pub id: String,
    /// Subject for display.
    pub subject: String,
    /// Document category.
    pub category: String,
    /// Format advertised for financial data.
    pub format: Option<DocumentFormat>,
    /// Date and time to which the document refers.
    pub reference: Option<DocumentTimestamp>,
    /// Date the bank made the document available.
    pub available_since: Option<Date>,
    /// Size reported by the bank.
    pub size: Option<u64>,
    /// Additional bank-supplied description.
    pub details: Option<String>,
}

impl From<Hifdl3> for DocumentEntry {
    fn from(value: Hifdl3) -> Self {
        Self {
            id: value.dokumentid,
            subject: value.betreff,
            category: value.dokumentenart,
            format: value.formatinformation.map(Into::into),
            reference: value.bezugszeitpunkt.map(timestamp),
            available_since: value.bereitstellungsdatum,
            size: value.dokumentgroesse,
            details: value.zusatzinformationen,
        }
    }
}

/// Content of a financial document or format-specific processing report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentContent {
    /// Identifies how to interpret the contents.
    pub format: DocumentFormat,
    /// Date and time to which the document refers.
    pub reference: Option<DocumentTimestamp>,
    /// Unmodified binary document, not a decoded financial record.
    pub bytes: Vec<u8>,
}

/// A downloaded document with its bank-assigned identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetrievedDocument {
    /// Identifier in the bank's document list.
    pub id: String,
    /// Contents and format metadata.
    pub content: DocumentContent,
}

impl From<Hifda3> for RetrievedDocument {
    fn from(value: Hifda3) -> Self {
        Self {
            id: value.dokumentid,
            content: DocumentContent {
                format: value.formatinformation.into(),
                reference: value.bezugszeitpunkt.map(timestamp),
                bytes: value.dokument,
            },
        }
    }
}

/// Result of submitting one document. Acceptance need not mean execution.
#[derive(Debug)]
pub struct DocumentSubmission {
    /// Bank-assigned IDs, if returned.
    pub document_ids: Vec<String>,
    /// Referenced feedback including processing references in 0010 or 3070.
    pub feedback: Vec<ResponseCode>,
}

/// Accepts only an affirmative upload response. A 3070 reference is not
/// evidence that the bank executed the document's instructions.
fn submission(page: ResponseSegments) -> Result<DocumentSubmission, Error> {
    check_unpaged(&page)?;
    let document_ids: Vec<_> = records::<Hifds3>(&page)?
        .into_iter()
        .filter_map(|row| row.dokumentid)
        .collect();
    if page.codes.iter().any(|c| {
        matches!(c.message.code(), "0030" | "0031")
            || (matches!(c.severity, Severity::Warning | Severity::Error)
                && c.message.code() != "3070")
    }) {
        return Err(Error::Protocol(
            "document submission not confirmed; check status before resubmitting",
        ));
    }
    if document_ids.is_empty()
        && !page
            .codes
            .iter()
            .any(|c| matches!(c.message.code(), "0010" | "0020" | "3070"))
    {
        return Err(Error::Protocol(
            "missing document submission acknowledgement",
        ));
    }
    Ok(DocumentSubmission {
        document_ids,
        feedback: page.codes,
    })
}

impl<T: Transport> Client<T> {
    /// Resolves the selected account and its permitted versioned layout.
    fn document_parameters<P: SegmentPayload>(
        &self,
        id: &AccountId,
        job: &'static str,
    ) -> Result<(NationalAccount, P), Error> {
        self.ensure_active()?;
        let caps = self.capabilities();
        caps.negotiate(id, job, P::TYPE, &[P::VERSION])?;
        let account = caps
            .account(id)?
            .account
            .clone()
            .ok_or(Error::Unsupported("missing national document account"))?;
        let parameters = caps
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported("missing document parameters"))?
            .decode_as()
            .map_err(Error::Decode)?;
        Ok((account, parameters))
    }

    /// Follows the bank's continuations without changing account or selector.
    async fn document_pages<P: SegmentPayload, R: SegmentPayload, D: From<R>>(
        &mut self,
        build: impl Fn(Option<String>) -> P,
    ) -> Result<Vec<D>, Error> {
        let mut seen = HashSet::new();
        let mut token = None;
        let mut result = Vec::new();
        loop {
            let page = self.exchange(build(token)).await?;
            let rows = records::<R>(&page)?;
            token = next_page(&page, &mut seen)?;
            let no_data = page.codes.iter().any(|c| c.message.code() == "3010");
            if no_data != rows.is_empty() || (no_data && token.is_some()) {
                return Err(Error::Protocol("missing or contradictory document records"));
            }
            result.extend(rows.into_iter().map(D::from));
            if token.is_none() {
                return Ok(result);
            }
        }
    }

    /// Lists available document IDs and metadata across all pages.
    pub fn list_documents(
        &mut self,
        account: &AccountId,
        filter: &DocumentFilter,
    ) -> Operation<impl Future<Output = Result<Vec<DocumentEntry>, Error>>> {
        self.steps.clone().run(async move {
            let (account, bpd) = self.document_parameters::<Hifdls3>(account, "HKFDL")?;
            if let Some(size) = filter.page_size {
                if !(1..=9999).contains(&size) {
                    return Err(Error::Protocol("invalid document page size"));
                }
                if !bpd.0.group.permits_entry_limit {
                    return Err(Error::Unsupported(
                        "bank does not permit a document list page size",
                    ));
                }
            }
            if matches!((filter.from, filter.through), (Some(a), Some(b)) if a > b) {
                return Err(Error::Protocol("reversed document date range"));
            }
            if filter.format.is_some() && filter.category.as_deref() != Some("Finanzdatenformat") {
                return Err(Error::Protocol(
                    "format requires Finanzdatenformat category",
                ));
            }
            self.document_pages::<_, Hifdl3, _>(|token| Hkfdl3 {
                kontoverbindung: account.clone(),
                von_datum: filter.from,
                bis_datum: filter.through,
                dokumentenart: filter.category.clone(),
                formatinformation: filter.format.as_ref().map(Into::into),
                maximale_anzahl_eintraege: filter.page_size.map(u64::from),
                aufsetzpunkt: token,
            })
            .await
        })
    }

    /// Retrieves a listed document, or all available documents without an ID.
    pub fn download_documents(
        &mut self,
        account: &AccountId,
        id: Option<&str>,
    ) -> Operation<impl Future<Output = Result<Vec<RetrievedDocument>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.document_parameters::<Hifdas3>(account, "HKFDA")?;
            if id == Some("") {
                return Err(Error::Protocol("empty document selector"));
            }
            let docs = self
                .document_pages::<_, Hifda3, RetrievedDocument>(|token| Hkfda3 {
                    kontoverbindung: account.clone(),
                    dokumentid: id.map(str::to_owned),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: token,
                })
                .await?;
            if id.is_some_and(|wanted| docs.iter().any(|doc| doc.id != wanted)) {
                return Err(Error::Protocol("unexpected downloaded document ID"));
            }
            Ok(docs)
        })
    }

    /// Retrieves processing reports for one submitted reference or all open ones.
    pub fn document_processing_status(
        &mut self,
        account: &AccountId,
        reference: Option<&str>,
    ) -> Operation<impl Future<Output = Result<Vec<DocumentContent>, Error>>> {
        self.steps.clone().run(async move {
            let (account, _) = self.document_parameters::<Hifdbs3>(account, "HKFDB")?;
            if reference == Some("") {
                return Err(Error::Protocol("empty processing reference"));
            }
            self.document_pages::<_, Hifdb3, _>(|token| Hkfdb3 {
                kontoverbindung: account.clone(),
                dokumentid: reference.map(str::to_owned),
                maximale_anzahl_eintraege: None,
                aufsetzpunkt: token,
            })
            .await
        })
    }

    /// Submits one document in an advertised format. Never resends on error.
    pub fn send_document(
        &mut self,
        account: &AccountId,
        content: DocumentContent,
    ) -> Operation<impl Future<Output = Result<DocumentSubmission, Error>>> {
        self.steps.clone().run(async move {
            let (account, offers) = self.document_parameters::<Hifdss3>(account, "HKFDS")?;
            if !content
                .format
                .advertised_by(&offers.parameter_dokument_senden.formatinformation_codiert)
            {
                return Err(Error::Unsupported(
                    "document format not advertised for upload",
                ));
            }
            if content.bytes.is_empty() {
                return Err(Error::Protocol("empty upload document"));
            }
            let page = self
                .exchange(Hkfds3 {
                    kontoverbindung: account,
                    formatinformation: (&content.format).into(),
                    dokument: content.bytes,
                    bezugszeitpunkt: content
                        .reference
                        .map(|(datum, uhrzeit)| ZeitstempelV1 { datum, uhrzeit }),
                })
                .await?;
            submission(page)
        })
    }
}

impl From<Hifdb3> for DocumentContent {
    fn from(value: Hifdb3) -> Self {
        Self {
            format: value.formatinformation.into(),
            reference: value.bezugszeitpunkt.map(timestamp),
            bytes: value.dokument,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{
        DocumentContent, DocumentFilter, DocumentFormat, DocumentSubmission, RetrievedDocument,
        submission,
    };
    use crate::{
        client::{Client, Error, services::flow_tests::reply},
        dialog::{
            DialogConfig,
            request::{ResponseCode, ResponseSegments},
        },
        segments::hi::{Hifda3, Hifdss3},
        transport::Transport,
        wire::parse_message,
    };

    /// Synthetic bank advertising a paged index and a single upload format.
    struct DocumentPeer(AtomicUsize);

    impl Transport for DocumentPeer {
        type Error = io::Error;
        async fn exchange(&self, wire: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
            let envelope = parse_message(wire).expect("synthetic message");
            let orders =
                parse_message(envelope[2].de(0, 0).expect("inner message")).expect("orders");
            let body = match n {
                1 => concat!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIFDLS:4:3:4+1+1+1+J:30'HIFDSS:5:3:4+1+1+1+9;ABC;2'",
                    "HIPINS:6:1:4+1+1+0+:::::HKFDL:N:HKFDS:N'HIUPA:7:4:4+12345+4+1'",
                    "HIUPD:8:6:4+1234567::280:10020030++12345+1+EUR+Holder++Giro++HKFDL:1+HKFDS:1'"
                ),
                2 | 3 => {
                    let order = orders
                        .iter()
                        .find(|s| s.seg_type() == "HKFDL")
                        .expect("list order");
                    assert_eq!(order.de(5, 0), Some(&b"1"[..]));
                    if n == 2 {
                        assert!(order.de(6, 0).is_none());
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::More:next'HIFDL:4:3:3+doc-1+First+Report'"
                    } else {
                        assert_eq!(order.de(6, 0), Some(&b"next"[..]));
                        "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIFDL:4:3:3+doc-2+Second+Report'"
                    }
                }
                4 => {
                    let order = orders
                        .iter()
                        .find(|s| s.seg_type() == "HKFDS")
                        .expect("upload");
                    assert_eq!(order.de(2, 0), Some(&[0, 255][..]));
                    return Err(io::Error::from(io::ErrorKind::ConnectionReset));
                }
                _ => panic!("unexpected document exchange"),
            };
            Ok(reply(n, body))
        }
    }

    /// Carries the selector across pages and never replays a lost upload.
    #[tokio::test]
    async fn follows_document_pages_and_checks_format_before_submission() {
        let mut client = Client::new(
            DocumentPeer(AtomicUsize::new(0)),
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("synthetic login"),
            crate::client::login::LoginStep::Ready(_)
        ));
        let id = *client.capabilities().accounts().next().expect("account").0;
        let rows = client
            .list_documents(
                &id,
                &DocumentFilter {
                    page_size: Some(1),
                    ..Default::default()
                },
            )
            .await
            .expect("list");
        assert_eq!(
            rows.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(),
            ["doc-1", "doc-2"]
        );
        let mut upload = DocumentContent {
            format: DocumentFormat {
                kind: "9".into(),
                name: "ABC".into(),
                version: "1".into(),
            },
            reference: None,
            bytes: vec![0, 255],
        };
        assert!(matches!(
            client.send_document(&id, upload.clone()).await,
            Err(Error::Unsupported(_))
        ));
        upload.format.version = "2".into();
        assert!(matches!(
            client.send_document(&id, upload).await,
            Err(Error::Transport(_))
        ));
    }

    /// Checks coded BPD triples against the binary document's format.
    #[test]
    fn offered_format_and_binary_content_survive_decoding() {
        let fixture = parse_message(
            b"HIFDSS:3:3:2+1+1+1+9;ABC;2:1;MT509;1'HIFDA:4:3:3+doc-7+1:MT509:1++@3@\x00'\xff'",
        )
        .expect("fixture");
        let offers = fixture[0]
            .decode_as::<Hifdss3>()
            .expect("BPD")
            .parameter_dokument_senden
            .formatinformation_codiert;
        let record = RetrievedDocument::from(fixture[1].decode_as::<Hifda3>().expect("download"));
        assert_eq!(record.id, "doc-7");
        assert_eq!(record.content.bytes, [0, b'\'', 255]);
        assert!(record.content.format.advertised_by(&offers));
        assert!(
            !DocumentFormat {
                version: "2".into(),
                ..record.content.format
            }
            .advertised_by(&offers)
        );
    }

    /// Rejects silent upload results and preserves processing references.
    #[test]
    fn submission_needs_evidence_but_not_an_id() {
        assert!(submission(ResponseSegments::new()).is_err());
        let mut authenticated = ResponseSegments::new();
        authenticated
            .codes
            .push(ResponseCode::new("0900".into(), "valid".into()));
        assert!(submission(authenticated).is_err());
        for pending in ["0030", "0031"] {
            let mut page = ResponseSegments::new();
            page.data = parse_message(b"HIFDS:4:3:3+doc-7'").expect("receipt");
            page.codes
                .push(ResponseCode::new(pending.into(), "release required".into()));
            assert!(submission(page).is_err());
        }
        let mut page = ResponseSegments::new();
        page.codes
            .push(ResponseCode::new("3070".into(), "processing".into()));
        page.codes[0].parameters.push("ref-42".into());
        let DocumentSubmission {
            document_ids,
            feedback,
        } = submission(page).expect("processing receipt");
        assert!(document_ids.is_empty());
        assert_eq!(feedback[0].parameters, ["ref-42"]);
    }
}
