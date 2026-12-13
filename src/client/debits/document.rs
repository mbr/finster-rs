//! Binds externally validated collection documents to their FinTS envelope.

use std::fmt;

use buchfink::{
    code::Currency,
    pain008::{self, AccountId, Code, Reader, Record, Sequence, Version},
};
use jiff::civil::Date;
use thiserror::Error;

use crate::field::{Amount, Decimal, Iban, business::sal::International};

/// Card clearing is negotiated separately from ordinary collections.
pub(super) const SCC: &str = Version::V00204.namespace();

/// Canonical namespace descriptors understood by the collection profile.
/// Legacy filenames and GBIC variants are not aliases for these descriptors.
pub const SUPPORTED_DESCRIPTORS: &[&str] = &[
    Version::V00102.namespace(),
    Version::V00108.namespace(),
    Version::V00202.namespace(),
    Version::V00302.namespace(),
    SCC,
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
        let (header, payment) = Self::read_group(&xml, &descriptor)?;
        let (metadata, details) = payment_metadata(payment, &header, descriptor)?;
        Ok(Self {
            xml,
            metadata,
            details,
        })
    }

    /// Requires a complete document containing exactly one payment group.
    fn read_group(
        xml: &[u8],
        descriptor: &str,
    ) -> Result<(pain008::Header, Record), DocumentError> {
        let mut reader = Reader::new(xml).map_err(|_| DocumentError::Xml)?;
        if reader.version().namespace() != descriptor {
            return Err(DocumentError::Profile("namespace"));
        }
        let payment = {
            let mut records = reader.records();
            match (records.next(), records.next()) {
                (Some(Ok(payment)), None) => payment,
                (Some(Err(_)), _) | (_, Some(Err(_))) => return Err(DocumentError::Xml),
                _ => return Err(DocumentError::Profile("PmtInf")),
            }
        };
        Ok((reader.header().clone(), payment))
    }

    /// Decodes the retained bytes for field-level amendment checks.
    pub(super) fn group(&self) -> Result<(pain008::Header, Record), DocumentError> {
        Self::read_group(&self.xml, &self.metadata.descriptor)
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

/// Rejects excess fractional digits even if they are trailing zeroes.
fn cents(value: rust_decimal::Decimal) -> Result<u64, DocumentError> {
    let factor = match value.scale() {
        0 => 100,
        1 => 10,
        2 => 1,
        _ => return Err(DocumentError::Profile("amount")),
    };
    u64::try_from(value.mantissa())
        .ok()
        .and_then(|n| n.checked_mul(factor))
        .ok_or(DocumentError::Profile("amount"))
}

/// Requires an IBAN rather than an alternative account identification.
fn iban(account: pain008::Account) -> Result<Iban, DocumentError> {
    let AccountId::Iban(value) = account.id else {
        return Err(DocumentError::Profile("IBAN"));
    };
    value.parse().map_err(|_| DocumentError::Profile("IBAN"))
}

/// Projects only the mandate details required by non-card collections.
fn mandate(tx: pain008::Transaction) -> Result<Mandate, DocumentError> {
    let mandate = tx
        .debit
        .and_then(|d| d.mandate)
        .ok_or(DocumentError::Profile("MndtRltdInf"))?;
    Ok(Mandate {
        id: mandate.id.ok_or(DocumentError::Profile("MndtId"))?,
        signed: mandate.signed.ok_or(DocumentError::Profile("DtOfSgntr"))?,
        debtor_name: tx
            .debtor
            .and_then(|d| d.name)
            .ok_or(DocumentError::Profile("Nm"))?,
        debtor_iban: iban(
            tx.debtor_account
                .ok_or(DocumentError::Profile("DbtrAcct"))?,
        )?,
    })
}

/// Derives payment information for a single homogeneous payment block.
fn payment_metadata(
    payment: Record,
    group: &pain008::Header,
    descriptor: String,
) -> Result<(Pain008Metadata, Details), DocumentError> {
    let ty = payment
        .payment_type
        .ok_or(DocumentError::Profile("PmtTpInf"))?;
    let Some(Code::Code(local)) = ty.instrument else {
        return Err(DocumentError::Profile("LclInstrm"));
    };
    let instrument = match local.as_str() {
        "CORE" => Instrument::Core,
        "COR1" => Instrument::Cor1,
        "B2B" => Instrument::B2b,
        "CARD" => Instrument::Card,
        _ => return Err(DocumentError::Profile("LclInstrm")),
    };
    if (instrument == Instrument::Card) != (descriptor == SCC) {
        return Err(DocumentError::Profile("SCC instrument"));
    }
    let sequence = ty.sequence;
    if sequence == Some(Sequence::Representment) {
        return Err(DocumentError::Profile("SeqTp"));
    }
    let creditor = International {
        iban: iban(payment.creditor_account)?,
        bic: payment
            .creditor_agent
            .institution
            .bic
            .ok_or(DocumentError::Profile("BIC"))?
            .parse()
            .map_err(|_| DocumentError::Profile("BIC"))?,
    };
    let count =
        u32::try_from(payment.transactions.len()).map_err(|_| DocumentError::Profile("NbOfTxs"))?;
    let mut details = Details::default();
    let mut sum = 0u64;
    for mut tx in payment.transactions {
        if tx.payment_type.is_some() {
            return Err(DocumentError::Profile("transaction PmtTpInf"));
        }
        if let Some(purpose) = tx.purpose.take() {
            let Code::Code(code) = purpose else {
                return Err(DocumentError::Profile("Purp"));
            };
            if code.len() != 4 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
                return Err(DocumentError::Profile("Purp"));
            }
            details.purpose_codes.push(code);
        }
        if tx.amount.currency != Currency::EUR {
            return Err(DocumentError::Profile("Ccy"));
        }
        let value = cents(tx.amount.value)?;
        if value == 0 {
            return Err(DocumentError::Profile("InstdAmt"));
        }
        sum = sum
            .checked_add(value)
            .ok_or(DocumentError::Profile("total"))?;
        if instrument != Instrument::Card {
            details.mandates.push(mandate(tx)?);
        }
    }
    for control in group.control_sum.into_iter().chain(payment.control_sum) {
        if cents(control)? != sum {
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
            creditor,
            collection_date: payment.collection_date,
            total,
            count,
            control_sum: group.control_sum.is_some(),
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

    /// A valid second group still falls outside the homogeneous FinTS profile.
    #[test]
    fn requires_one_group_in_the_attested_namespace() {
        let xml = collection();
        let payment = xml
            .split_once("<PmtInf>")
            .expect("start")
            .1
            .split_once("</PmtInf>")
            .expect("end")
            .0;
        let two = xml
            .replace("<NbOfTxs>2", "<NbOfTxs>4")
            .replace("22.10", "44.20")
            .replace("</PmtInf>", &format!("</PmtInf><PmtInf>{payment}</PmtInf>"));
        assert!(
            Pain008::from_validated_document(two.into_bytes(), SUPPORTED_DESCRIPTORS[0]).is_err()
        );
        assert!(
            Pain008::from_validated_document(xml.into_bytes(), SUPPORTED_DESCRIPTORS[1]).is_err()
        );
    }

    /// Rejects inconsistent monetary fields, ambiguous paths and DTDs.
    #[test]
    fn rejects_ambiguous_documents() {
        for (old, new) in [
            ("22.10", "22.11"),
            ("11.05", "11.005"),
            ("11.05", "11.050"),
            ("22.10", "22.100"),
            ("Ccy='EUR'", "Ccy='USD'"),
            ("2</NbOfTxs>", "1</NbOfTxs>"),
            ("<PmtInf>", "<PmtInf/><PmtInf>"),
            ("<Cd>CORE", "<Cd xmlns='other'>CORE"),
            ("CORE", "CO<!--split-->RE"),
            ("CORE", "CARD"),
            ("<Cd>RENT</Cd>", "<Prtry>RENT</Prtry>"),
            ("<MndtId>A1</MndtId>", ""),
            ("<Dbtr><Nm>Example</Nm></Dbtr>", ""),
            ("</BIC>", "</BIC><BICFI>INGDDEFFXXX</BICFI>"),
            (
                "<Document",
                "<?xml version='1.0' encoding='ISO-8859-1'?><Document",
            ),
            (
                "<Document",
                "<?xml version='1.0' encoding='UTF8'?><Document",
            ),
            (
                "<Document",
                "<!DOCTYPE Document SYSTEM 'external'><Document",
            ),
            ("<Dbtr>", "<PmtTpInf/><Dbtr>"),
            ("<InstdAmt ", "<PmtTpInf/><InstdAmt "),
            ("</Document>", "</Document><Document/>"),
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
