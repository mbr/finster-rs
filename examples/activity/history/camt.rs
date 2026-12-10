//! Projects booked entries from FinTS `HICAZ` account reports.

use finster::client::Error;
use jiff::fmt::temporal::DateTimeParser;
use roxmltree::{Document, Node, ParsingOptions};

use super::Entry;

/// Account report schema with a scalar entry status.
pub(super) const V02: &str = "urn:iso:std:iso:20022:tech:xsd:camt.052.001.02";
/// Account report schema with a status choice.
pub(super) const V08: &str = "urn:iso:std:iso:20022:tech:xsd:camt.052.001.08";

/// Reassembles ordered booked fields, preserving document and report order.
pub(super) fn parse(documents: Vec<Vec<u8>>, descriptor: &str) -> Result<Vec<Entry>, Error> {
    if !matches!(descriptor, V02 | V08) {
        return Err(Error::Unsupported("unsupported camt.052 descriptor"));
    }
    let input_size = documents.iter().map(Vec::len).sum::<usize>();
    let mut budget = input_size.saturating_mul(4);
    let mut entries = Vec::new();
    let mut bytes = Vec::new();
    let mut tag_start = 0;
    let mut may_be_complete = false;
    for field in documents {
        let previous_len = bytes.len();
        if bytes.is_empty() {
            bytes = field;
        } else {
            bytes.extend(field);
        }
        // FinTS fields delimit documents except when a page splits a field.
        // Scan new bytes only. XML, not this hint, decides completeness.
        for (i, &byte) in bytes.iter().enumerate().skip(previous_len) {
            match byte {
                b'<' => tag_start = i,
                b'>' => {
                    if let Some(name) = bytes[tag_start..i].strip_prefix(b"</") {
                        let name = name.trim_ascii_end();
                        may_be_complete |= name == b"Document" || name.ends_with(b":Document");
                    }
                    tag_start = i + 1;
                }
                _ => (),
            }
        }
        if !may_be_complete {
            continue;
        }
        // A comment or CDATA can imitate the closing tag. Bound retry work.
        budget = budget
            .checked_sub(bytes.len())
            .ok_or(Error::Protocol("excessive camt.052 XML fragmentation"))?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        let Ok(doc) = Document::parse_with_options(
            text,
            ParsingOptions {
                nodes_limit: 500_000,
                ..Default::default()
            },
        ) else {
            continue;
        };
        let root = doc.root_element();
        if !root.has_tag_name((descriptor, "Document")) {
            return Err(Error::Protocol("camt.052 namespace or root mismatch"));
        }
        let body = required(root, "BkToCstmrAcctRpt")?;
        let mut reports = children(body, "Rpt").peekable();
        if reports.peek().is_none() {
            return Err(Error::Protocol("missing camt.052 report"));
        }
        for report in reports {
            for entry in children(report, "Ntry") {
                let status = required(entry, "Sts")?;
                let code = if descriptor == V08 {
                    required(status, "Cd")?
                } else {
                    status
                };
                match text_value(code)? {
                    "BOOK" => entries.push(booked(entry)?),
                    "PDNG" | "INFO" => (),
                    _ => return Err(Error::Protocol("unknown camt.052 entry status")),
                }
            }
        }
        bytes.clear();
        tag_start = 0;
        may_be_complete = false;
    }
    if !bytes.is_empty() {
        return Err(Error::Protocol("invalid or incomplete camt.052 XML"));
    }
    Ok(entries)
}

/// Selects immediate children in the enclosing schema.
fn children<'a, 'b>(
    parent: Node<'a, 'b>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'b>> {
    let ns = parent.tag_name().namespace();
    parent.children().filter(move |n| {
        n.is_element() && n.tag_name().namespace() == ns && n.tag_name().name() == name
    })
}

/// Requires an unambiguous entry or envelope field.
fn required<'a, 'b>(parent: Node<'a, 'b>, name: &'static str) -> Result<Node<'a, 'b>, Error> {
    let mut fields = children(parent, name);
    let field = fields
        .next()
        .ok_or(Error::Protocol("missing camt.052 field"))?;
    if fields.next().is_some() {
        return Err(Error::Protocol("duplicate camt.052 field"));
    }
    Ok(field)
}

/// Reads simple content without silently truncating nested markup.
fn text_value<'a>(node: Node<'a, '_>) -> Result<&'a str, Error> {
    if node.children().count() == 1
        && let Some(s) = node.text().map(str::trim).filter(|s| !s.is_empty())
    {
        Ok(s)
    } else {
        Err(Error::Protocol("invalid camt.052 field content"))
    }
}

/// Projects one posting, not one row per underlying batch transaction.
fn booked(entry: Node<'_, '_>) -> Result<Entry, Error> {
    let booking = required(entry, "BookgDt")?;
    let (date_node, timed) = match (
        children(booking, "Dt").next(),
        children(booking, "DtTm").next(),
    ) {
        (Some(_), None) => (required(booking, "Dt")?, false),
        (None, Some(_)) => (required(booking, "DtTm")?, true),
        _ => return Err(Error::Protocol("invalid camt.052 booking date choice")),
    };
    let pieces = DateTimeParser::new()
        .parse_pieces(text_value(date_node)?)
        .map_err(|_| Error::Protocol("invalid camt.052 booking date"))?;
    if pieces.time().is_some() != timed {
        return Err(Error::Protocol("invalid camt.052 booking date"));
    }
    let amount = required(entry, "Amt")?;
    let ccy = amount
        .attribute("Ccy")
        .filter(|s| s.len() == 3 && s.bytes().all(|c| c.is_ascii_uppercase()))
        .ok_or(Error::Protocol("invalid camt.052 currency"))?;
    let magnitude = text_value(amount)?;
    let (whole, fraction) = magnitude.split_once('.').unwrap_or((magnitude, ""));
    if whole.is_empty() && fraction.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(Error::Protocol("invalid camt.052 amount"));
    }
    let sign = match text_value(required(entry, "CdtDbtInd")?)? {
        "CRDT" => "+",
        "DBIT" => "-",
        _ => return Err(Error::Protocol("invalid camt.052 credit/debit indicator")),
    };
    let mut description = children(entry, "NtryDtls")
        .flat_map(|details| children(details, "TxDtls"))
        .flat_map(|tx| children(tx, "RmtInf"))
        .flat_map(|remittance| children(remittance, "Ustrd"))
        .map(text_value)
        .collect::<Result<Vec<_>, _>>()?;
    if description.is_empty()
        && let Some(info) = children(entry, "AddtlNtryInf").next()
    {
        description.push(text_value(info)?);
    }
    Ok(Entry {
        date: pieces.date(),
        amount: format!("{sign}{magnitude} {ccy}"),
        description: description.join(" "),
    })
}

#[cfg(test)]
mod tests {
    use super::{V02, V08, parse};

    /// Wraps synthetic report contents in the negotiated envelope.
    fn document(ns: &str, entries: &str) -> String {
        format!(
            r#"<?xml version="1.0"?><Document xmlns="{ns}"><BkToCstmrAcctRpt><Rpt>{entries}</Rpt></BkToCstmrAcctRpt></Document>"#
        )
    }

    #[test]
    fn reassembles_fields_and_reads_only_booked_entry_amounts() {
        for (ns, status) in [(V02, "BOOK"), (V08, "<Cd>BOOK</Cd>")] {
            let posting = format!(
                r#"<Ntry><Amt Ccy="EUR">12.30</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>{status}</Sts><BookgDt><DtTm>2025-03-01T23:59:00-03:00</DtTm></BookgDt><NtryDtls><TxDtls><Amt Ccy="USD">100</Amt><RmtInf><Ustrd>Caf&#233; &amp; tea</Ustrd><Ustrd>invoice</Ustrd></RmtInf></TxDtls></NtryDtls></Ntry>"#
            );
            let first = document(ns, &posting);
            let second = document(
                ns,
                &format!(
                    "{}{}",
                    posting.replace("BOOK", "PDNG"),
                    posting.replace("DBIT", "CRDT").replace(
                        "<DtTm>2025-03-01T23:59:00-03:00</DtTm>",
                        "<Dt>2025-03-02</Dt>"
                    )
                ),
            );
            let fields = first
                .bytes()
                .map(|b| vec![b])
                .chain([second.into_bytes()])
                .collect();
            let entries = parse(fields, ns).expect("synthetic reports");
            assert_eq!(entries.len(), 2);
            assert_eq!(entries[0].date.to_string(), "2025-03-01");
            assert_eq!(entries[0].amount, "-12.30 EUR");
            assert_eq!(entries[0].description, "Caf\u{e9} & tea invoice");
            assert_eq!(entries[1].amount, "+12.30 EUR");
            assert_eq!(entries[1].date.to_string(), "2025-03-02");
        }
    }

    #[test]
    fn rejects_descriptor_mismatch_and_unfinished_final_document() {
        let empty = document(V08, "").into_bytes();
        assert!(parse(vec![empty.clone()], V02).is_err());
        assert!(parse(vec![empty, b"<Document".to_vec()], V08).is_err());
    }
}
