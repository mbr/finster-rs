//! Lists and delivers electronic account statements.

use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::{Pages, has_no_entries, national};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::ResponseSegments,
    field::schema::{codes::StatementFormat, layouts::UnterstuetzteCamtmessagesV1},
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
    wire::ParsedSegment,
};

/// Identifies the statement or set of statements to retrieve.
#[derive(Clone, Debug, Default)]
pub enum StatementSelector {
    /// Requests the bank's default (current or not yet retrieved) statements.
    #[default]
    Current,
    /// Retrieves a previously issued statement, optionally scoped to a year.
    Number {
        /// Bank-assigned statement number.
        number: u64,
        /// Statement year if required to disambiguate the number.
        year: Option<u64>,
    },
    /// Retrieves a previously issued statement by document ID.
    Document(String),
}

/// Chooses the delivery protocol and the caller's accepted format.
#[derive(Clone, Debug)]
pub enum StatementDelivery {
    /// Requests the specified conventional statement format.
    Conventional(StatementFormat),
    /// Requests a PDF via the dedicated PDF statement service.
    Pdf,
    /// Requests an exact camt.053 descriptor supported by the caller.
    Camt(String),
}

/// Preserves all metadata and receipt information alongside the statement.
pub enum StatementDocument {
    /// Conventional statement, national account layout.
    Conventional3(hi::Hieka3),
    /// Conventional statement, international account layout.
    Conventional4(hi::Hieka4),
    /// Conventional statement with optional historical identification.
    Conventional5(hi::Hieka5),
    /// Conventional statement with optional document ID.
    Conventional6(hi::Hieka6),
    /// PDF bytes with any transport-level base64 encoding removed.
    Pdf1(hi::Hiekp1),
    /// PDF bytes and metadata with any base64 encoding removed.
    Pdf2(hi::Hiekp2),
    /// camt statement with its descriptor and bank metadata.
    Camt(hi::Hieca1),
}

impl StatementDocument {
    /// Returns the document as delivered to the archive, without transport encoding.
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Conventional3(d) => &d.gebuchte_umsaetze,
            Self::Conventional4(d) => &d.gebuchte_umsaetze,
            Self::Conventional5(d) => &d.gebuchte_umsaetze,
            Self::Conventional6(d) => &d.gebuchte_umsaetze,
            Self::Pdf1(d) => &d.gebuchte_umsaetze,
            Self::Pdf2(d) => &d.gebuchte_umsaetze,
            Self::Camt(d) => &d.gebuchte_umsaetze,
        }
    }

    /// Identifies the format of these bytes, including the exact camt descriptor.
    pub fn format(&self) -> StatementDelivery {
        match self {
            Self::Conventional3(d) => StatementDelivery::Conventional(d.kontoauszugsformat),
            Self::Conventional4(d) => StatementDelivery::Conventional(d.kontoauszugsformat),
            Self::Conventional5(d) => StatementDelivery::Conventional(d.kontoauszugsformat),
            Self::Conventional6(d) => StatementDelivery::Conventional(d.kontoauszugsformat),
            Self::Pdf1(_) | Self::Pdf2(_) => StatementDelivery::Pdf,
            Self::Camt(d) => StatementDelivery::Camt(d.camtdescriptor.clone()),
        }
    }

    /// Rejects inconsistent identifiers before delivery or acknowledgement.
    fn verify(
        &self,
        iban: Option<&crate::field::Iban>,
        bic: Option<&crate::field::Bic>,
        number: Option<u64>,
        year: Option<u64>,
        document_id: Option<&str>,
    ) -> Result<(), Error> {
        macro_rules! numbered {
            ($d:expr, $id:expr) => {
                (
                    $d.iban_konto.as_ref(),
                    $d.bic_konto.as_ref(),
                    $d.kontoauszugsnummer,
                    $d.kontoauszugsjahr,
                    $id,
                )
            };
        }
        let (actual_iban, actual_bic, actual_number, actual_year, actual_id) = match self {
            Self::Conventional3(d) => (
                d.iban_konto.as_ref(),
                d.bic_konto.as_ref(),
                None,
                None,
                None,
            ),
            Self::Conventional4(d) => (
                d.iban_konto.as_ref(),
                d.bic_konto.as_ref(),
                None,
                None,
                None,
            ),
            Self::Conventional5(d) => numbered!(d, None),
            Self::Conventional6(d) => numbered!(d, d.dokumentenid.as_deref()),
            Self::Pdf1(_) => return Ok(()),
            Self::Pdf2(d) => numbered!(d, None),
            Self::Camt(d) => numbered!(d, None),
        };
        if actual_iban.is_some() && actual_iban != iban {
            return Err(Error::Protocol(
                "statement IBAN does not match selected account",
            ));
        }
        if actual_bic.zip(bic).is_some_and(|(a, b)| a != b) {
            return Err(Error::Protocol(
                "statement BIC does not match selected account",
            ));
        }
        if actual_number.zip(number).is_some_and(|(a, b)| a != b)
            || actual_year.zip(year).is_some_and(|(a, b)| a != b)
            || actual_id.zip(document_id).is_some_and(|(a, b)| a != b)
            || (actual_number.is_some() && actual_id.is_some())
        {
            return Err(Error::Protocol(
                "statement identifier does not match request",
            ));
        }
        Ok(())
    }

    /// Returns the bank's receipt token, if supplied.
    fn receipt(&self) -> Option<&[u8]> {
        match self {
            Self::Conventional3(d) => &d.quittungscode,
            Self::Conventional4(d) => &d.quittungscode,
            Self::Conventional5(d) => &d.quittungscode,
            Self::Conventional6(d) => &d.quittungscode,
            Self::Pdf1(d) => &d.quittungscode,
            Self::Pdf2(d) => &d.quittungscode,
            Self::Camt(d) => &d.quittungscode,
        }
        .as_deref()
    }
}

/// Bank's statement index record, preserving version-specific metadata.
pub enum StatementIndexEntry {
    /// Statement identified by number and possibly year.
    National(hi::Hikau1),
    /// Numbered statement listed for an international account.
    International(hi::Hikau2),
    /// Statement identified by either number or document ID.
    DocumentOrNumber(hi::Hikau3),
}

impl StatementIndexEntry {
    /// Whether the listed statement can be fetched from the bank.
    pub fn available(&self) -> bool {
        match self {
            Self::National(e) => e.abholung_moeglich_j_n,
            Self::International(e) => e.abholung_moeglich_j_n,
            Self::DocumentOrNumber(e) => e.abholung_moeglich_j_n,
        }
    }

    /// Returns the bank's historical selector, never the default query.
    pub fn selector(&self) -> Result<StatementSelector, Error> {
        let (number, year) = match self {
            Self::National(e) => (e.kontoauszugsnummer, e.jahr),
            Self::International(e) => (e.kontoauszugsnummer, e.jahr),
            Self::DocumentOrNumber(e) => match (e.kontoauszugsnummer, &e.dokumentenid) {
                (Some(n), None) => (n, e.jahr),
                (None, Some(id)) => return Ok(StatementSelector::Document(id.clone())),
                _ => {
                    return Err(Error::Protocol(
                        "HIKAU:3 requires exactly one statement identifier",
                    ));
                }
            },
        };
        Ok(StatementSelector::Number { number, year })
    }
}

/// Decodes the index layout selected for the request.
fn index_entry(version: u16, seg: &ParsedSegment) -> Result<StatementIndexEntry, Error> {
    Ok(match version {
        1 => StatementIndexEntry::National(decode(seg)?),
        2 => StatementIndexEntry::International(decode(seg)?),
        3 => {
            let entry: hi::Hikau3 = decode(seg)?;
            if entry.kontoauszugsnummer.is_some() == entry.dokumentenid.is_some() {
                return Err(Error::Protocol(
                    "HIKAU:3 requires exactly one statement identifier",
                ));
            }
            StatementIndexEntry::DocumentOrNumber(entry)
        }
        _ => return Err(Error::Unsupported("HKKAU version")),
    })
}

/// Checks the precise segment type and version, then decodes its body.
fn decode<P: SegmentPayload>(seg: &ParsedSegment) -> Result<P, Error> {
    seg.decode_as().map_err(Error::Decode)
}

/// Decodes a document and verifies its negotiated format before delivery.
fn document(
    format: &StatementDelivery,
    version: u16,
    base64: bool,
    seg: &ParsedSegment,
) -> Result<StatementDocument, Error> {
    macro_rules! conventional {
        ($ty:ident, $variant:ident, $fmt:expr) => {{
            let doc: hi::$ty = decode(seg)?;
            if doc.kontoauszugsformat != *$fmt {
                return Err(Error::Protocol("unexpected statement format"));
            }
            StatementDocument::$variant(doc)
        }};
    }
    Ok(match (format, version) {
        (StatementDelivery::Conventional(fmt), 3) => conventional!(Hieka3, Conventional3, fmt),
        (StatementDelivery::Conventional(fmt), 4) => conventional!(Hieka4, Conventional4, fmt),
        (StatementDelivery::Conventional(fmt), 5) => conventional!(Hieka5, Conventional5, fmt),
        (StatementDelivery::Conventional(fmt), 6) => conventional!(Hieka6, Conventional6, fmt),
        (StatementDelivery::Camt(fmt), 1) => {
            let doc: hi::Hieca1 = decode(seg)?;
            if &doc.camtdescriptor != fmt {
                return Err(Error::Protocol("unexpected camt descriptor"));
            }
            StatementDocument::Camt(doc)
        }
        (StatementDelivery::Pdf, 1) => {
            let mut doc: hi::Hiekp1 = decode(seg)?;
            doc.gebuchte_umsaetze = decode_pdf(&doc.gebuchte_umsaetze)?;
            StatementDocument::Pdf1(doc)
        }
        (StatementDelivery::Pdf, 2) => {
            let mut doc: hi::Hiekp2 = decode(seg)?;
            if base64 {
                doc.gebuchte_umsaetze = decode_pdf(&doc.gebuchte_umsaetze)?;
            }
            StatementDocument::Pdf2(doc)
        }
        _ => return Err(Error::Unsupported("statement version")),
    })
}

/// Removes the PDF transfer encoding specified by the bank.
fn decode_pdf(data: &[u8]) -> Result<Vec<u8>, Error> {
    STANDARD
        .decode(data)
        .map_err(|_| Error::Protocol("invalid base64 in PDF statement"))
}

/// Gets a page's data only when consistent with its referenced feedback.
fn data(response: &ResponseSegments) -> Result<&[ParsedSegment], Error> {
    if has_no_entries(response) != response.data.is_empty() {
        return Err(Error::Protocol("missing or contradictory statement data"));
    }
    Ok(&response.data)
}

/// Download settings from the exact selected parameter segment.
struct Settings {
    /// Whether a statement number and year can be used.
    historical: bool,
    /// Whether to acknowledge this reply before proceeding.
    receipt: bool,
    /// Whether the bank permits requesting one document per reply.
    limit_allowed: bool,
    /// Whether PDF contents use base64.
    encoded: bool,
}

/// Checks that the requested format is offered under these bank parameters.
fn settings(seg: &ParsedSegment, format: &StatementDelivery) -> Result<Settings, Error> {
    macro_rules! conventional {
        ($ty:ident, $fmt:expr) => {{
            let p = decode::<hi::$ty>(seg)?.parameter_kontoauszug;
            if !p.unterstuetzte_kontoauszugsformate.contains($fmt) {
                return Err(Error::Unsupported("statement format not offered"));
            }
            Settings {
                historical: p.kontoauszugsnummer_erlaubt,
                receipt: p.quittierung_benoetigt,
                limit_allowed: p.eingabe_anzahl_eintraege_erlaubt,
                encoded: false,
            }
        }};
    }
    Ok(match (format, seg.version()) {
        (StatementDelivery::Conventional(f), 3) => conventional!(Hiekas3, f),
        (StatementDelivery::Conventional(f), 4) => conventional!(Hiekas4, f),
        (StatementDelivery::Conventional(f), 5) => conventional!(Hiekas5, f),
        (StatementDelivery::Conventional(f), 6) => conventional!(Hiekas6, f),
        (StatementDelivery::Pdf, 1) => {
            let p = decode::<hi::Hiekps1>(seg)?;
            Settings {
                historical: p.kontoauszugsnummer_erlaubt,
                receipt: p.quittierung_benoetigt,
                limit_allowed: p.eingabe_anzahl_eintraege_erlaubt,
                encoded: true,
            }
        }
        (StatementDelivery::Pdf, 2) => {
            let p = decode::<hi::Hiekps2>(seg)?;
            Settings {
                historical: p.kontoauszugsnummer_erlaubt,
                receipt: p.quittierung_benoetigt,
                limit_allowed: p.eingabe_anzahl_eintraege_erlaubt,
                encoded: p.base64_kodiert,
            }
        }
        (StatementDelivery::Camt(f), 1) => {
            let p = decode::<hi::Hiecas1>(seg)?.parameter_kontoauszug_camt;
            let version = f.strip_prefix("urn:iso:std:iso:20022:tech:xsd:camt.053.001.");
            if !version.is_some_and(|v| v.len() == 2 && v.bytes().all(|b| b.is_ascii_digit()))
                || !p.unterstuetzte_camtdatenformate.contains(f)
            {
                return Err(Error::Unsupported("camt descriptor not offered"));
            }
            Settings {
                historical: p.kontoauszugsnummer_erlaubt,
                receipt: p.quittierung_benoetigt,
                limit_allowed: p.eingabe_anzahl_eintraege_erlaubt,
                encoded: false,
            }
        }
        _ => return Err(Error::Unsupported("statement parameters")),
    })
}

/// Matches the account layout to the negotiated request version.
enum Address {
    /// Uses the domestic account identifiers from UPD.
    National(crate::field::NationalAccount),
    /// Uses international identifiers as negotiated for this dialog.
    International(crate::field::schema::layouts::KontoverbindungInternationalV1),
}

impl<T: Transport> Client<T> {
    /// Lists the available statements for one account across all pages.
    pub fn list_statements(
        &mut self,
        id: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<StatementIndexEntry>, Error>>> {
        self.steps.clone().run(async move {
            let v = self
                .capabilities()
                .negotiate(id, "HKKAU", "HIKAUS", &[3, 2, 1])?;
            let account = if v == 1 {
                Address::National(national(self.capabilities().account(id)?)?)
            } else {
                Address::International(self.account_identifiers(id).await?)
            };
            let mut pages = Pages::default();
            let mut entries = vec![];
            let mut cursor = None;
            loop {
                macro_rules! list {
                    ($ty:ident,$field:ident,$acct:expr) => {
                        self.exchange(hk::$ty {
                            $field: $acct,
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: cursor,
                        })
                        .await?
                    };
                }
                let page = match (&account, v) {
                    (Address::National(a), 1) => {
                        list!(Hkkau1, kontoverbindung_auftraggeber, a.clone())
                    }
                    (Address::International(a), 2) => {
                        list!(Hkkau2, kontoverbindung_international, super::copy_kti(a))
                    }
                    (Address::International(a), 3) => {
                        list!(Hkkau3, kontoverbindung_international, super::copy_kti(a))
                    }
                    _ => return Err(Error::Unsupported("HKKAU layout")),
                };
                cursor = pages.next(&page)?;
                for seg in data(&page)? {
                    entries.push(index_entry(v, seg)?);
                }
                if cursor.is_none() {
                    return Ok(entries);
                }
            }
        })
    }

    /// Delivers each page to `store` before acknowledging receipt to the bank.
    ///
    /// Return success from `store` only after preserving the documents. A later
    /// error does not undo delivery or acknowledgement of earlier pages.
    pub fn download_statements(
        &mut self,
        id: &AccountId,
        format: StatementDelivery,
        selector: StatementSelector,
        mut store: impl FnMut(Vec<StatementDocument>) -> Result<(), Error>,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            let (job, bpd, versions): (_, _, &[u16]) = match (&format, &selector) {
                (StatementDelivery::Conventional(_), StatementSelector::Document(_)) => {
                    ("HKEKA", "HIEKAS", &[6])
                }
                (StatementDelivery::Conventional(_), _) => ("HKEKA", "HIEKAS", &[6, 5, 4, 3]),
                (_, StatementSelector::Document(_)) => {
                    return Err(Error::Unsupported("document ID requires HKEKA:6"));
                }
                (StatementDelivery::Pdf, _) => ("HKEKP", "HIEKPS", &[2, 1]),
                (StatementDelivery::Camt(_), _) => ("HKECA", "HIECAS", &[1]),
            };
            let caps = self.capabilities();
            caps.check_account(id, job)?;
            let mut selected = None;
            for &v in versions {
                let Some(parameter) = caps.parameter(bpd, v) else {
                    continue;
                };
                let params = match settings(parameter, &format) {
                    Ok(p) => p,
                    Err(Error::Unsupported(_)) => continue,
                    Err(e) => return Err(e),
                };
                if !params.historical && matches!(selector, StatementSelector::Number { .. }) {
                    continue;
                }
                caps.negotiate_bank(bpd, &[v])?;
                selected = Some((v, params));
                break;
            }
            let (v, params) = selected.ok_or(Error::Unsupported(
                "no offered statement layout supports this query",
            ))?;
            let (number, year, docid) = match selector {
                StatementSelector::Current => (None, None, None),
                StatementSelector::Document(id) => (None, None, Some(id)),
                StatementSelector::Number { number, year } => (Some(number), year, None),
            };
            if params.receipt {
                self.statement_followup(id, "HKQTG", "HIQTGS")?;
            }
            let upd = caps.account(id)?;
            let upd_iban = upd.iban.clone();
            let upd_bic = super::information::extension_bic(upd.extension.as_deref())?;
            let limit = (params.receipt && params.limit_allowed).then_some(1);
            let account = if v == 3 && job == "HKEKA" {
                Address::National(national(self.capabilities().account(id)?)?)
            } else {
                Address::International(self.account_identifiers(id).await?)
            };
            let mut pages = Pages::default();
            let mut cursor = None;
            loop {
                macro_rules! fetch {
                    ($ty:ident, $($field:ident : $value:expr),+) => {
                        self.exchange(hk::$ty {
                            $($field: $value,)+
                            kontoauszugsnummer: number,
                            kontoauszugsjahr: year,
                            maximale_anzahl_eintraege: limit,
                            aufsetzpunkt: cursor,
                        }).await?
                    };
                }
                let page = match (&format, v, &account) {
                    (StatementDelivery::Conventional(f), 3, Address::National(a)) => {
                        fetch!(Hkeka3,kontoverbindung_auftraggeber:a.clone(),kontoauszugsformat:Some(*f))
                    }
                    (StatementDelivery::Conventional(f), 4, Address::International(a)) => {
                        fetch!(Hkeka4,kontoverbindung_international:super::copy_kti(a),kontoauszugsformat:Some(*f))
                    }
                    (StatementDelivery::Conventional(f), 5, Address::International(a)) => {
                        fetch!(Hkeka5,kontoverbindung_international:super::copy_kti(a),kontoauszugsformat:Some(*f))
                    }
                    (StatementDelivery::Conventional(f), 6, Address::International(a)) => {
                        fetch!(Hkeka6,kontoverbindung_international:super::copy_kti(a),kontoauszugsformat:Some(*f),dokumentenid:docid.clone())
                    }
                    (StatementDelivery::Camt(f), 1, Address::International(a)) => {
                        fetch!(Hkeca1,kontoverbindung_international:super::copy_kti(a),unterstuetzte_camtmessages:UnterstuetzteCamtmessagesV1{camtdescriptor:vec![f.clone()]})
                    }
                    (StatementDelivery::Pdf, 1, Address::International(a)) => {
                        fetch!(Hkekp1,kontoverbindung_international:super::copy_kti(a))
                    }
                    (StatementDelivery::Pdf, 2, Address::International(a)) => {
                        fetch!(Hkekp2,kontoverbindung_international:super::copy_kti(a))
                    }
                    _ => return Err(Error::Unsupported("statement request layout")),
                };
                cursor = pages.next(&page)?;
                let (iban, bic) = match &account {
                    Address::International(a) => (
                        a.iban.as_ref().or(upd_iban.as_ref()),
                        a.bic.as_ref().or(upd_bic.as_ref()),
                    ),
                    Address::National(_) => (upd_iban.as_ref(), upd_bic.as_ref()),
                };
                let docs = data(&page)?
                    .iter()
                    .map(|s| {
                        let doc = document(&format, v, params.encoded, s)?;
                        doc.verify(iban, bic, number, year, docid.as_deref())?;
                        Ok::<_, Error>(doc)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if !docs.is_empty() {
                    let receipt = params.receipt.then(|| receipt_code(&docs));
                    store(docs)?;
                    if let Some(quittungscode) = receipt.transpose()? {
                        self.service_receipt(quittungscode).await?;
                    }
                }
                if cursor.is_none() {
                    return Ok(());
                }
            }
        })
    }
}

/// Rejects pages that cannot be acknowledged with one unambiguous code.
fn receipt_code(docs: &[StatementDocument]) -> Result<Option<Vec<u8>>, Error> {
    let mut codes = docs.iter().map(StatementDocument::receipt);
    let first = codes.next().flatten();
    if codes.any(|code| code != first) {
        return Err(Error::Unsupported(
            "multiple receipt codes in a single statement page",
        ));
    }
    Ok(first.map(<[u8]>::to_vec))
}

#[cfg(test)]
mod tests {
    use std::{
        convert::Infallible,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use sec::Secret;

    use super::{
        StatementDelivery, StatementDocument, StatementIndexEntry, document, index_entry,
        receipt_code, settings,
    };
    use crate::{
        client::Client, dialog::DialogConfig, field::schema::codes::StatementFormat, parse_message,
        transport::Transport, wire::ParsedSegment,
    };

    /// Deterministic peer requiring pagination followed by delivery and receipt.
    #[derive(Default)]
    struct Peer(AtomicUsize, Option<&'static str>);

    impl Transport for Peer {
        type Error = Infallible;
        async fn exchange(&self, bytes: &[u8]) -> Result<Vec<u8>, Self::Error> {
            let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
            let outer = parse_message(bytes).expect("signed envelope");
            let inner =
                parse_message(outer[2].de(0, 0).expect("order container")).expect("signed orders");
            let job = &inner[1];
            let reply = match n {
                1 if self.1.is_some() => concat!(
                    "HIRMG:2:2+0010::OK'HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIEKAS:4:6:4+1+1+1+J:J:N:1'HIQTGS:5:1:4+1+1+1'",
                    "HIPINS:6:1:4+1+1+0+:::::HKEKA:N:HKQTG:N'HIUPA:7:4:4+12345+4+0'",
                    "HIUPD:8:6:4+0123::280:10020030+DE89370400440532013000+12345+1+EUR+Holder++++HKEKA:1'",
                    "HIUPD:9:6:4+++12345+++Holder++++HKQTG:1'"
                ),
                2 if self.1.is_some() => {
                    assert_eq!((job.seg_type(), job.version()), ("HKEKA", 6));
                    assert_eq!(job.de(6, 0), Some(&b"ARCH42"[..]));
                    self.1.expect("mismatched reply fixture")
                }
                _ if self.1.is_some() => panic!("mismatched document must not be acknowledged"),
                1 => concat!(
                    "HIRMG:2:2+0010::OK'",
                    "HIBPA:3:3:4+3+280:10020030+Bank+1+1:2:3+300+100'",
                    "HIKAUS:4:1:4+1+1+1'HIEKAS:5:3:4+1+1+1+J:J:N:1'HIQTGS:6:1:4+1+1+1'",
                    "HIPINS:7:1:4+1+1+0+:::::HKKAU:N:HKEKA:N:HKQTG:N'HIUPA:8:4:4+12345+4+0'",
                    "HIUPD:9:6:4+0123::280:10020030++12345+1+EUR+Holder++++HKKAU:1+HKEKA:1'",
                    "HIUPD:10:6:4+++12345+++Holder++++HKQTG:1'"
                ),
                2 => {
                    assert_eq!((job.seg_type(), job.version()), ("HKKAU", 1));
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+3040::partial:NEXT'HIKAU:4:1:3+12+2+J+2025'"
                }
                3 => {
                    assert_eq!(job.seg_type(), "HKKAU");
                    assert_eq!(job.de(2, 0), Some(&b"NEXT"[..]));
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIKAU:4:1:3+13+2+J+2025'"
                }
                4 => {
                    assert_eq!((job.seg_type(), job.version()), ("HKEKA", 3));
                    assert_eq!(job.de(2, 0), Some(&b"12"[..]));
                    assert_eq!(job.de(3, 0), Some(&b"2025"[..]));
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIEKA:4:3:3+1+20250101:20250131+@4@DATA'"
                }
                5 => {
                    assert_eq!((job.seg_type(), job.version()), ("HKQTG", 1));
                    assert!(job.de(0, 0).is_none_or(|d| d.is_empty()));
                    "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::receipt'"
                }
                _ => panic!("unexpected exchange {n}"),
            };
            let trailer = reply.matches('\'').count() + 2;
            let tail = format!(
                "+300+4711+{n}+4711:{n}'HNVSK:998:3+PIN:1+998+1+1::2+1:20020610:102044+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:12345:V:0:0+0'HNVSD:999:1+@{}@{reply}'HNHBS:{trailer}:1+{n}'",
                reply.len()
            );
            Ok(format!("HNHBK:1:3+{:012}{tail}", 22 + tail.len()).into_bytes())
        }
    }

    /// Binds the scripted bank to a new dialog and retrieves its account handle.
    async fn login(peer: Peer) -> (Client<Peer>, crate::client::capabilities::AccountId) {
        let mut client = Client::new(
            peer,
            DialogConfig {
                bank_code: "10020030".into(),
                user_id: "12345".into(),
                pin: Secret::new("test".into()),
                system_id: Some("2".into()),
            },
        );
        assert!(matches!(
            client.login().await.expect("initialize"),
            crate::client::login::LoginStep::Ready
        ));
        let account = *client
            .capabilities()
            .accounts()
            .next()
            .expect("fixture account")
            .0;
        (client, account)
    }

    #[tokio::test]
    async fn wrong_account_or_document_is_not_delivered_or_acknowledged() {
        for (reply, message) in [
            (
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIEKA:4:6:3+1+20250101++++@4@DATA++++DE12500105170648489890++++++ARCH42'",
                "statement IBAN does not match selected account",
            ),
            (
                "HIRMG:2:2+0010::OK'HIRMS:3:2:3+0020::OK'HIEKA:4:6:3+1+20250101++++@4@DATA++++DE89370400440532013000++++++ARCH43'",
                "statement identifier does not match request",
            ),
        ] {
            let (mut client, account) = login(Peer(AtomicUsize::new(0), Some(reply))).await;
            let result = client
                .download_statements(
                    &account,
                    StatementDelivery::Conventional(StatementFormat::Mt940),
                    super::StatementSelector::Document("ARCH42".into()),
                    |_| panic!("incorrect document delivered"),
                )
                .await;
            assert!(
                matches!(result,Err(crate::client::Error::Protocol(m)) if m == message),
                "unexpected result {result:?}"
            );
            assert_eq!(client.transport.0.load(Ordering::SeqCst), 2);
        }
    }

    #[tokio::test]
    async fn follows_index_cursor_and_acknowledges_archived_statement() {
        let (mut client, account) = login(Peer::default()).await;
        let entries = client
            .list_statements(&account)
            .await
            .expect("statement list");
        assert_eq!(entries.len(), 2);
        assert!(entries[0].available());
        let selector = entries[0].selector().expect("historical selector");
        let mut deliveries = 0;
        client
            .download_statements(
                &account,
                StatementDelivery::Conventional(StatementFormat::Mt940),
                selector,
                |docs| {
                    assert_eq!(docs.len(), 1);
                    assert_eq!(docs[0].bytes(), b"DATA");
                    deliveries += 1;
                    Ok(())
                },
            )
            .await
            .expect("acknowledged document");
        assert_eq!(deliveries, 1);
        assert_eq!(client.transport.0.load(Ordering::SeqCst), 5);
    }

    /// Reads a single synthetic bank segment with a job reference.
    fn segment(wire: &[u8]) -> ParsedSegment {
        parse_message(wire)
            .expect("valid fixture")
            .pop()
            .expect("one segment")
    }

    #[test]
    fn pdf_transfer_encoding_depends_on_version_and_parameters() {
        let f = StatementDelivery::Pdf;
        let s = segment(b"HIEKP:4:1:3+@8@JVBERg==+@2@?:'");
        let doc = document(&f, 1, false, &s).expect("decoded v1");
        let StatementDocument::Pdf1(p) = &doc else {
            panic!("wrong document")
        };
        assert_eq!(p.gebuchte_umsaetze, b"%PDF");
        assert_eq!(
            receipt_code(&[doc]).expect("one receipt").as_deref(),
            Some(&b"?:"[..])
        );
        let bpd = segment(b"HIEKPS:6:2:4+1+1+1+J:J:N:N'");
        let p = settings(&bpd, &f).expect("v2 parameters");
        assert!(p.receipt && p.historical && !p.encoded);
        let s = segment(b"HIEKP:4:2:3+@4@%PDF+20250101:20250131'");
        let StatementDocument::Pdf2(d) = document(&f, 2, p.encoded, &s).expect("binary pdf") else {
            panic!("wrong document")
        };
        assert_eq!(d.gebuchte_umsaetze, b"%PDF");
        assert!(document(&f, 2, true, &s).is_err());
        assert!(document(&f, 1, false, &s).is_err());
    }

    #[test]
    fn index_preserves_document_identity_without_inventing_a_number() {
        let s = segment(b"HIKAU:5:3:3++2+J+++++ARCH42'");
        let StatementIndexEntry::DocumentOrNumber(row) =
            index_entry(3, &s).expect("document entry")
        else {
            panic!("wrong layout")
        };
        assert_eq!(row.dokumentenid.as_deref(), Some("ARCH42"));
        assert!(row.abholung_moeglich_j_n);
        assert!(index_entry(3, &segment(b"HIKAU:5:3:3+12+2+J+++++ARCH42'")).is_err());
    }
}
