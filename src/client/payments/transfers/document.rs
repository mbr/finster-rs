//! Checks supplied ISO 20022 credit transfer documents without rewriting them.

use jiff::civil::Date;
use roxmltree::{Document, Node, ParsingOptions};

use crate::client::Error;

/// Returns whether a descriptor has an implemented credit transfer layout.
pub fn supported_descriptor(value: &str) -> bool {
    matches!(
        value,
        "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"
            | "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09"
    )
}

/// An externally schema-validated UTF-8 transfer document and its FinTS URN.
/// The client checks envelope agreement, not the complete ISO or DFU schema.
#[derive(Clone, Copy)]
pub struct TransferDocument<'a> {
    /// Bank format identifier.
    descriptor: &'a str,
    /// Original binary data element.
    bytes: &'a [u8],
}

/// Values checked across one payment information group.
pub(crate) struct Summary {
    /// Number of individual transfer instructions.
    pub count: u64,
    /// Exact EUR minor units.
    pub cents: u64,
    /// Execution date in the document.
    pub date: Date,
    /// Local instrument for this group.
    pub instrument: Option<String>,
    /// Whether the document explicitly requests individual booking.
    pub separate_bookings: bool,
    /// Purpose codes supplied on the transactions.
    pub purposes: Vec<String>,
    /// Service level for this group.
    pub service: Option<String>,
}

/// Reports an unsupported or inconsistent document structure.
fn invalid() -> Error {
    Error::Protocol("invalid or unsupported credit transfer document")
}

/// Looks up an unambiguous direct child in its parent's namespace.
fn optional<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Result<Option<Node<'a, 'i>>, Error> {
    let mut children = n
        .children()
        .filter(|x| x.is_element() && x.tag_name().name() == name);
    let first = children.next();
    if children.next().is_some()
        || first.is_some_and(|x| x.tag_name().namespace() != n.tag_name().namespace())
    {
        return Err(invalid());
    }
    Ok(first)
}

/// Requires a unique direct child.
fn child<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Result<Node<'a, 'i>, Error> {
    optional(n, name)?.ok_or_else(invalid)
}

/// Extracts an unmixed scalar value.
fn text<'a>(n: Node<'a, '_>) -> Result<&'a str, Error> {
    if n.children().count() != 1 {
        return Err(invalid());
    }
    n.text().ok_or_else(invalid)
}

/// Converts decimal euros to minor units without floating point or rounding.
fn cents(s: &str) -> Result<u64, Error> {
    let (a, b) = s.split_once('.').unwrap_or((s, ""));
    if a.is_empty() || b.len() > 2 || !s.bytes().all(|c| c == b'.' || c.is_ascii_digit()) {
        return Err(invalid());
    }
    let minor = match b.len() {
        0 => 0,
        1 => b.parse::<u64>().map_err(|_| invalid())? * 10,
        _ => b.parse().map_err(|_| invalid())?,
    };
    a.parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(100))
        .and_then(|n| n.checked_add(minor))
        .ok_or_else(invalid)
}

impl<'a> TransferDocument<'a> {
    /// Checks the XML root and exact format URN before accepting a document.
    pub fn new(descriptor: &'a str, bytes: &'a [u8]) -> Result<Self, Error> {
        let doc = Self { descriptor, bytes };
        doc.parse()?;
        Ok(doc)
    }
    /// Returns the original format identifier.
    pub fn descriptor(&self) -> &'a str {
        self.descriptor
    }
    /// Returns the original unmodified document bytes.
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }
    /// Parses a bounded UTF-8 document with external entities disabled.
    pub(crate) fn parse(&self) -> Result<Document<'a>, Error> {
        if !supported_descriptor(self.descriptor) || self.bytes.len() > 16 * 1024 * 1024 {
            return Err(invalid());
        }
        let xml = std::str::from_utf8(self.bytes).map_err(|_| invalid())?;
        let doc = Document::parse_with_options(
            xml,
            ParsingOptions {
                nodes_limit: 500_000,
                ..Default::default()
            },
        )
        .map_err(|_| invalid())?;
        let root = doc.root_element();
        if !root.has_tag_name((self.descriptor, "Document"))
            || root.children().filter(Node::is_element).count() != 1
        {
            return Err(invalid());
        }
        child(root, "CstmrCdtTrfInitn")?;
        Ok(doc)
    }
    /// Checks one payment group and derives totals from individual transactions.
    pub(crate) fn inspect(&self, iban: &str, bic: Option<&str>) -> Result<Summary, Error> {
        let doc = self.parse()?;
        let init = child(doc.root_element(), "CstmrCdtTrfInitn")?;
        let p = child(init, "PmtInf")?;
        let h = child(init, "GrpHdr")?;
        if text(child(child(child(p, "DbtrAcct")?, "Id")?, "IBAN")?)? != iban
            || text(child(p, "PmtMtd")?)? != "TRF"
        {
            return Err(invalid());
        }
        let agent = child(child(p, "DbtrAgt")?, "FinInstnId")?;
        let id = optional(
            agent,
            if self.descriptor.ends_with(".09") {
                "BICFI"
            } else {
                "BIC"
            },
        )?
        .map(text)
        .transpose()?;
        if id != bic {
            return Err(invalid());
        }
        let d = child(p, "ReqdExctnDt")?;
        let calendar = text(if self.descriptor.ends_with(".09") {
            child(d, "Dt")?
        } else {
            d
        })?;
        let date: Date = calendar.parse().map_err(|_| invalid())?;
        if date.to_string() != calendar {
            return Err(invalid());
        }
        let ty = optional(p, "PmtTpInf")?;
        let code = |name| -> Result<Option<String>, Error> {
            ty.map(|t| optional(t, name))
                .transpose()?
                .flatten()
                .map(|n| Ok(text(child(n, "Cd")?)?.to_owned()))
                .transpose()
        };
        let mut sum = 0u64;
        let mut count = 0u64;
        let mut purposes = Vec::new();
        for tx in p
            .children()
            .filter(|x| x.has_tag_name((self.descriptor, "CdtTrfTxInf")))
        {
            if optional(tx, "PmtTpInf")?.is_some() {
                return Err(invalid());
            }
            if let Some(purpose) = optional(tx, "Purp")? {
                purposes.push(text(child(purpose, "Cd")?)?.to_owned());
            }
            let amt = child(child(tx, "Amt")?, "InstdAmt")?;
            if amt.attribute("Ccy") != Some("EUR") {
                return Err(invalid());
            }
            let value = cents(text(amt)?)?;
            if value == 0 {
                return Err(invalid());
            }
            sum = sum.checked_add(value).ok_or_else(invalid)?;
            count += 1;
        }
        if count == 0 || text(child(h, "NbOfTxs")?)?.parse::<u64>() != Ok(count) {
            return Err(invalid());
        }
        for node in [h, p] {
            if let Some(ctrl) = optional(node, "CtrlSum")?
                && cents(text(ctrl)?)? != sum
            {
                return Err(invalid());
            }
        }
        if let Some(n) = optional(p, "NbOfTxs")?
            && text(n)?.parse::<u64>() != Ok(count)
        {
            return Err(invalid());
        }
        let separate_bookings = match optional(p, "BtchBookg")?.map(text).transpose()? {
            Some("false" | "0") => true,
            Some("true" | "1") | None => false,
            _ => return Err(invalid()),
        };
        Ok(Summary {
            separate_bookings,
            count,
            cents: sum,
            date,
            purposes,
            instrument: code("LclInstrm")?,
            service: code("SvcLvl")?,
        })
    }
    /// Reads the unique creditor account and bank for a recipient-bound order.
    pub(super) fn recipient(&self) -> Result<(String, String), Error> {
        let d = self.parse()?;
        let tx = child(
            child(child(d.root_element(), "CstmrCdtTrfInitn")?, "PmtInf")?,
            "CdtTrfTxInf",
        )?;
        let iban = text(child(child(child(tx, "CdtrAcct")?, "Id")?, "IBAN")?)?;
        let bic = text(child(
            child(child(tx, "CdtrAgt")?, "FinInstnId")?,
            if self.descriptor.ends_with(".09") {
                "BICFI"
            } else {
                "BIC"
            },
        )?)?;
        Ok((iban.to_owned(), bic.to_owned()))
    }
    /// Requires a single transaction on the supplied debtor account.
    pub fn single_account(&self, iban: &str, bic: Option<&str>) -> Result<(), Error> {
        if self.inspect(iban, bic)?.count != 1 {
            return Err(invalid());
        }
        Ok(())
    }
}
