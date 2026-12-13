//! Binds externally validated collection documents to their FinTS envelope.

use std::{fmt, str};

use jiff::civil::Date;
use roxmltree::{Document, Node, ParsingOptions};
use thiserror::Error;

use crate::field::{Amount, Decimal, Iban, business::sal::International};

/// Canonical namespace descriptors understood by the collection profile.
/// Legacy filenames and GBIC variants are not aliases for these descriptors.
pub const SUPPORTED_DESCRIPTORS: &[&str] = &[
    "urn:iso:std:iso:20022:tech:xsd:pain.008.001.02",
    "urn:iso:std:iso:20022:tech:xsd:pain.008.001.08",
    "urn:iso:std:iso:20022:tech:xsd:pain.008.002.02",
    "urn:iso:std:iso:20022:tech:xsd:pain.008.003.02",
    "urn:iso:std:iso:20022:tech:xsd:pain.008.002.04",
];

/// Local collection instrument declared at payment-information level.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Instrument {
    /// Basic SEPA direct debit.
    Core,
    /// Historical expedited consumer debit.
    Cor1,
    /// Business-to-business debit.
    B2b,
    /// SEPA card clearing.
    Card,
}

/// Position of the collection in its mandate sequence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sequence {
    /// First collection.
    First,
    /// Subsequent recurring collection.
    Recurring,
    /// Last collection.
    Final,
    /// Non-recurring collection.
    OneOff,
}

/// Independently asserted metadata for an externally validated document.
#[derive(Clone, Eq, PartialEq)]
pub struct Pain008Metadata {
    /// Exact FinTS descriptor, also the XML root namespace in this profile.
    pub descriptor: String,
    /// Instrument shared by every transaction.
    pub instrument: Instrument,
    /// Creditor account and agent identifiers.
    pub creditor: International,
    /// Sum of the individual EUR instructed amounts.
    pub total: Amount,
    /// Number of individual transactions.
    pub count: u32,
    /// Collection date shared by every transaction.
    pub collection_date: Date,
    /// Payment-level sequence type, when supplied.
    pub sequence: Option<Sequence>,
    /// Whether the group header explicitly supplies the checked control sum.
    pub control_sum: bool,
}

/// A document outside the supported profile, or inconsistent with its envelope.
#[derive(Debug, Error)]
pub enum DocumentError {
    /// The bytes were not supported UTF-8 XML.
    #[error("invalid collection XML")]
    Xml,
    /// The document or its descriptor fell outside the supported subset.
    #[error("unsupported or inconsistent collection field: {0}")]
    Profile(&'static str),
    /// The supplied metadata disagreed with the payment information.
    #[error("attested collection metadata differs from XML")]
    Attestation,
}

/// Mandate and debtor identified by one direct-debit transaction.
#[derive(Clone, Eq, PartialEq)]
pub struct Mandate {
    /// Mandate reference assigned by the creditor.
    pub id: String,
    /// Date on which the debtor signed.
    pub signed: Date,
    /// Name of the debtor.
    pub debtor_name: String,
    /// Account to be debited.
    pub debtor_iban: Iban,
}

/// Transaction-level details needed for inventory and BPD checks.
#[derive(Clone, Default, Eq, PartialEq)]
struct Details {
    /// Non-card mandate references in document order.
    mandates: Vec<Mandate>,
    /// Supplied ISO purpose codes in document order.
    purpose_codes: Vec<String>,
}

/// Immutable original bytes and checked payment metadata.
#[derive(Clone, Eq, PartialEq)]
pub struct Pain008 {
    /// Original binary data element, never reserialized.
    xml: Vec<u8>,
    /// Payment information bound to the binary document.
    metadata: Pain008Metadata,
    /// Checked transaction details.
    details: Details,
}

impl fmt::Debug for Pain008 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pain008")
            .field("descriptor", &self.metadata.descriptor)
            .finish_non_exhaustive()
    }
}

impl Pain008 {
    /// Imports a caller-validated SEPA collection and derives the FinTS fields.
    ///
    /// The caller must validate the exact bytes against the schema and scheme
    /// rules for `descriptor`, and verify authorization to collect. This checks
    /// the namespace, payment block and totals, not the complete XML schema.
    pub fn from_validated_document(xml: Vec<u8>, descriptor: &str) -> Result<Self, DocumentError> {
        Self::parse(xml, descriptor.to_owned())
    }

    /// Attests that these exact bytes passed external schema and business-rule
    /// validation, including mandate, address and scheme-specific constraints.
    /// Checks the asserted envelope fields independently; this is not an XSD
    /// validator and does not establish mandate authorization.
    pub fn attest(xml: Vec<u8>, metadata: Pain008Metadata) -> Result<Self, DocumentError> {
        let parsed = Self::parse(xml, metadata.descriptor.clone())?;
        if parsed.metadata != metadata {
            return Err(DocumentError::Attestation);
        }
        Ok(parsed)
    }

    /// Reads bank inventory without regenerating or normalizing the bytes.
    pub(crate) fn parse(xml: Vec<u8>, descriptor: String) -> Result<Self, DocumentError> {
        if !SUPPORTED_DESCRIPTORS.contains(&descriptor.as_str()) {
            return Err(DocumentError::Profile("descriptor"));
        }
        if xml.len() > 16 * 1024 * 1024 {
            return Err(DocumentError::Profile("document size"));
        }
        let text = str::from_utf8(&xml).map_err(|_| DocumentError::Xml)?;
        // Reject even empty and external-only DTDs: another consumer of the
        // original bytes must not resolve an external subset ignored here.
        if text.contains("<!DOCTYPE") {
            return Err(DocumentError::Xml);
        }
        let doc = Document::parse_with_options(
            text,
            ParsingOptions {
                nodes_limit: 250_000,
                ..ParsingOptions::default()
            },
        )
        .map_err(|_| DocumentError::Xml)?;
        let text = text.trim_start_matches('\u{feff}');
        if let Some(decl) = text
            .strip_prefix("<?xml")
            .filter(|s| s.starts_with(char::is_whitespace))
            .and_then(|s| s.split_once("?>"))
            .map(|(d, _)| d)
            && let Some((_, enc)) = decl.split_once("encoding")
        {
            let value = enc
                .trim_start()
                .strip_prefix('=')
                .ok_or(DocumentError::Xml)?
                .trim_start();
            if !value.get(..7).is_some_and(|v| {
                v.eq_ignore_ascii_case("\"utf-8\"") || v.eq_ignore_ascii_case("'utf-8'")
            }) {
                return Err(DocumentError::Xml);
            }
        }
        let root = doc.root_element();
        if !root.has_tag_name((descriptor.as_str(), "Document"))
            || root
                .descendants()
                .filter(Node::is_element)
                .any(|n| n.tag_name().namespace() != Some(&descriptor))
        {
            return Err(DocumentError::Profile("namespace"));
        }
        let message = child(root, "CstmrDrctDbtInitn")?;
        if root.children().filter(Node::is_element).count() != 1 {
            return Err(DocumentError::Profile("Document"));
        }
        let group = child(message, "GrpHdr")?;
        let payment = child(message, "PmtInf")?;
        let (metadata, details) = payment_metadata(payment, group, descriptor)?;
        Ok(Self {
            xml,
            metadata,
            details,
        })
    }

    /// Returns the unmodified binary data element.
    pub fn xml(&self) -> &[u8] {
        &self.xml
    }
    /// Returns the envelope information checked against the XML.
    pub fn metadata(&self) -> &Pain008Metadata {
        &self.metadata
    }
    /// Returns mandate references for non-card transactions in document order.
    pub fn mandates(&self) -> &[Mandate] {
        &self.details.mandates
    }

    /// Returns all explicitly supplied transaction purpose codes.
    pub fn purpose_codes(&self) -> &[String] {
        &self.details.purpose_codes
    }

    /// Checks an exact descriptor against the applicable BPD list. The operation
    /// chooses the list; this method never falls back to global HISPAS formats.
    pub fn is_supported_by(&self, formats: &[String]) -> bool {
        formats.contains(&self.metadata.descriptor)
    }
}

/// Reads an optional singleton without ignoring duplicate fields.
fn optional<'a, 'i>(
    n: Node<'a, 'i>,
    name: &'static str,
) -> Result<Option<Node<'a, 'i>>, DocumentError> {
    let mut fields = n.children().filter(|c| c.has_tag_name(name));
    let value = fields.next();
    if fields.next().is_some() {
        return Err(DocumentError::Profile(name));
    }
    Ok(value)
}

/// Requires an unambiguous element in its parent's namespace.
fn child<'a, 'i>(n: Node<'a, 'i>, name: &'static str) -> Result<Node<'a, 'i>, DocumentError> {
    optional(n, name)?.ok_or(DocumentError::Profile(name))
}

/// Reads a scalar without accepting mixed or split content.
fn scalar<'a>(n: Node<'a, '_>) -> Result<&'a str, DocumentError> {
    if n.children().count() != 1 || !n.first_child().is_some_and(|c| c.is_text()) {
        return Err(DocumentError::Profile("scalar"));
    }
    n.text()
        .filter(|s| !s.trim().is_empty())
        .ok_or(DocumentError::Profile("scalar"))
}

/// Rejects date-times and extended years rather than discarding components.
fn date(n: Node<'_, '_>) -> Result<Date, DocumentError> {
    let s = scalar(n)?;
    if s.len() != 10
        || !s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
    {
        return Err(DocumentError::Profile("date"));
    }
    s.parse().map_err(|_| DocumentError::Profile("date"))
}

/// Parses the decimal subset representable exactly in euro cents.
fn cents(s: &str) -> Result<u64, DocumentError> {
    let err = || DocumentError::Profile("amount");
    let (units, frac) = s.split_once('.').unwrap_or((s, ""));
    if units.is_empty()
        || frac.len() > 2
        || !units
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(err());
    }
    let minor = frac
        .bytes()
        .zip([10, 1])
        .map(|(d, w)| u64::from(d - b'0') * w)
        .sum();
    units
        .parse::<u64>()
        .ok()
        .and_then(|u| u.checked_mul(100))
        .and_then(|n| n.checked_add(minor))
        .ok_or_else(err)
}

/// Derives payment information for a single homogeneous payment block.
fn payment_metadata(
    p: Node<'_, '_>,
    group: Node<'_, '_>,
    descriptor: String,
) -> Result<(Pain008Metadata, Details), DocumentError> {
    if scalar(child(p, "PmtMtd")?)? != "DD" {
        return Err(DocumentError::Profile("PmtMtd"));
    }
    let ty = child(p, "PmtTpInf")?;
    let local = child(ty, "LclInstrm")?;
    if local.children().filter(Node::is_element).count() != 1 {
        return Err(DocumentError::Profile("LclInstrm"));
    }
    let instrument = match scalar(child(local, "Cd")?)? {
        "CORE" => Instrument::Core,
        "COR1" => Instrument::Cor1,
        "B2B" => Instrument::B2b,
        "CARD" => Instrument::Card,
        _ => return Err(DocumentError::Profile("LclInstrm")),
    };
    if (instrument == Instrument::Card) != descriptor.ends_with("pain.008.002.04") {
        return Err(DocumentError::Profile("SCC instrument"));
    }
    let sequence = optional(ty, "SeqTp")?
        .map(|n| match scalar(n)? {
            "FRST" => Ok(Sequence::First),
            "RCUR" => Ok(Sequence::Recurring),
            "FNAL" => Ok(Sequence::Final),
            "OOFF" => Ok(Sequence::OneOff),
            _ => Err(DocumentError::Profile("SeqTp")),
        })
        .transpose()?;
    let iban = scalar(child(child(child(p, "CdtrAcct")?, "Id")?, "IBAN")?)?
        .parse()
        .map_err(|_| DocumentError::Profile("IBAN"))?;
    let agent = child(child(p, "CdtrAgt")?, "FinInstnId")?;
    let bic = match (optional(agent, "BIC")?, optional(agent, "BICFI")?) {
        (Some(n), None) | (None, Some(n)) => scalar(n)?
            .parse()
            .map_err(|_| DocumentError::Profile("BIC"))?,
        _ => return Err(DocumentError::Profile("BIC")),
    };
    let collection_date = date(child(p, "ReqdColltnDt")?)?;
    let mut details = Details::default();
    let mut count = 0;
    let mut sum = 0u64;
    for tx in p.children().filter(|c| c.has_tag_name("DrctDbtTxInf")) {
        if optional(tx, "PmtTpInf")?.is_some() {
            return Err(DocumentError::Profile("transaction PmtTpInf"));
        }
        if let Some(purpose) = optional(tx, "Purp")? {
            let code = scalar(child(purpose, "Cd")?)?;
            if purpose.children().filter(Node::is_element).count() != 1
                || code.len() != 4
                || !code.bytes().all(|b| b.is_ascii_uppercase())
            {
                return Err(DocumentError::Profile("Purp"));
            }
            details.purpose_codes.push(code.to_owned());
        }
        if instrument != Instrument::Card {
            let mandate = child(child(tx, "DrctDbtTx")?, "MndtRltdInf")?;
            details.mandates.push(Mandate {
                id: scalar(child(mandate, "MndtId")?)?.to_owned(),
                signed: date(child(mandate, "DtOfSgntr")?)?,
                debtor_name: scalar(child(child(tx, "Dbtr")?, "Nm")?)?.to_owned(),
                debtor_iban: scalar(child(child(child(tx, "DbtrAcct")?, "Id")?, "IBAN")?)?
                    .parse()
                    .map_err(|_| DocumentError::Profile("debtor IBAN"))?,
            });
        }
        let amount = child(tx, "InstdAmt")?;
        if amount.attribute("Ccy") != Some("EUR") {
            return Err(DocumentError::Profile("Ccy"));
        }
        let value = cents(scalar(amount)?)?;
        if value == 0 {
            return Err(DocumentError::Profile("InstdAmt"));
        }
        sum = sum
            .checked_add(value)
            .ok_or(DocumentError::Profile("total"))?;
        count += 1;
    }
    if count == 0 {
        return Err(DocumentError::Profile("DrctDbtTxInf"));
    }
    let group_count = child(group, "NbOfTxs")?;
    for n in Some(group_count).into_iter().chain(optional(p, "NbOfTxs")?) {
        let value = scalar(n)?;
        if !value.bytes().all(|b| b.is_ascii_digit()) || value.parse::<u32>() != Ok(count) {
            return Err(DocumentError::Profile("NbOfTxs"));
        }
    }
    let control = optional(group, "CtrlSum")?;
    for n in control.into_iter().chain(optional(p, "CtrlSum")?) {
        if cents(scalar(n)?)? != sum {
            return Err(DocumentError::Profile("CtrlSum"));
        }
    }
    let total = Amount {
        value: Decimal::from_parts(sum, 2).map_err(|_| DocumentError::Profile("total"))?,
        currency: "EUR".parse().expect("EUR is a currency code"),
    };
    Ok((
        Pain008Metadata {
            descriptor,
            instrument,
            sequence,
            creditor: International { iban, bic },
            collection_date,
            total,
            count,
            control_sum: control.is_some(),
        },
        details,
    ))
}

#[cfg(test)]
mod tests {
    use super::{DocumentError, Instrument, Pain008, SUPPORTED_DESCRIPTORS, Sequence};

    /// Constructs the payment fields consumed by the envelope checker.
    fn collection() -> String {
        let ns = SUPPORTED_DESCRIPTORS[0];
        let tx = "<DrctDbtTxInf><InstdAmt Ccy='EUR'>11.05</InstdAmt><DrctDbtTx><MndtRltdInf><MndtId>A1</MndtId><DtOfSgntr>2024-01-01</DtOfSgntr></MndtRltdInf></DrctDbtTx><Dbtr><Nm>Example</Nm></Dbtr><DbtrAcct><Id><IBAN>DE89370400440532013000</IBAN></Id></DbtrAcct><Purp><Cd>RENT</Cd></Purp></DrctDbtTxInf>";
        format!(
            "<Document xmlns='{ns}'><CstmrDrctDbtInitn><GrpHdr><NbOfTxs>2</NbOfTxs><CtrlSum>22.10</CtrlSum></GrpHdr><PmtInf><PmtMtd>DD</PmtMtd><PmtTpInf><LclInstrm><Cd>CORE</Cd></LclInstrm><SeqTp>RCUR</SeqTp></PmtTpInf><ReqdColltnDt>2025-03-19</ReqdColltnDt><CdtrAcct><Id><IBAN>DE12500105170648489890</IBAN></Id></CdtrAcct><CdtrAgt><FinInstnId><BIC>INGDDEFFXXX</BIC></FinInstnId></CdtrAgt>{tx}{tx}</PmtInf></CstmrDrctDbtInitn></Document>"
        )
    }

    /// Checks exact arithmetic, mandate projection, and immutable source bytes.
    #[test]
    fn binds_original_document_to_metadata() {
        let xml = collection().into_bytes();
        let doc =
            Pain008::parse(xml.clone(), SUPPORTED_DESCRIPTORS[0].into()).expect("profile fields");
        let meta = doc.metadata();
        assert_eq!(
            (
                meta.count,
                meta.total.value.coefficient(),
                meta.total.value.scale()
            ),
            (2, 221, 1)
        );
        assert_eq!(meta.sequence, Some(Sequence::Recurring));
        assert!(meta.control_sum);
        assert_eq!(doc.mandates()[1].id, "A1");
        assert_eq!(doc.purpose_codes(), &["RENT", "RENT"]);
        assert_eq!(
            Pain008::attest(xml.clone(), meta.clone())
                .expect("consistent attestation")
                .xml(),
            xml
        );
        let mut wrong = meta.clone();
        wrong.instrument = Instrument::B2b;
        assert!(matches!(
            Pain008::attest(xml, wrong),
            Err(DocumentError::Attestation)
        ));
    }

    /// Rejects inconsistent monetary fields, ambiguous paths and DTDs.
    #[test]
    fn rejects_ambiguous_documents() {
        for (old, new) in [
            ("22.10", "22.11"),
            ("11.05", "11.005"),
            ("Ccy='EUR'", "Ccy='USD'"),
            ("2</NbOfTxs>", "1</NbOfTxs>"),
            ("<PmtInf>", "<PmtInf/><PmtInf>"),
            ("<Cd>CORE", "<Cd xmlns='other'>CORE"),
            (
                "<Document",
                "<!DOCTYPE Document SYSTEM 'external'><Document",
            ),
            ("<Dbtr>", "<PmtTpInf/><Dbtr>"),
        ] {
            let xml = collection().replacen(old, new, 1);
            assert!(
                Pain008::parse(xml.into_bytes(), SUPPORTED_DESCRIPTORS[0].into()).is_err(),
                "accepted {new}"
            );
        }
    }

    /// Checks redaction even for caller-supplied attestation data.
    #[test]
    fn debug_omits_financial_data() {
        let doc =
            Pain008::from_validated_document(collection().into_bytes(), SUPPORTED_DESCRIPTORS[0])
                .expect("profile");
        let mut meta = doc.metadata().clone();
        meta.descriptor = "untrusted".into();
        let output = format!("{doc:?} {meta:?} {:?}", doc.mandates());
        for secret in [
            "untrusted",
            "DE12",
            "INGDDEFF",
            "221",
            "Example",
            "A1",
            "RENT",
            "2025",
        ] {
            assert!(!output.contains(secret));
        }
    }
}
