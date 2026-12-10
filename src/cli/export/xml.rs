//! Lossless framing of booked CAMT reports from FinTS binary fields.

use finster::client::Error;
use roxmltree::{Document, Node, ParsingOptions};

/// Bounds the aggregate payload before parsing or duplicating any documents.
const MAX_BYTES: usize = 32 * 1024 * 1024;
/// Bounds iteration even when a response consists of empty fields.
const MAX_FIELDS: usize = 65_536;
/// Bounds per-document allocations across a response.
const MAX_DOCUMENTS: usize = 4096;
/// Reports a framing failure without including financial data.
const INVALID_XML: Error = Error::Protocol("invalid booked CAMT XML");

/// Reassembles booked fields in wire order and verifies each report envelope.
///
/// Between bare roots, prefer the first field boundary in XML miscellany
/// that splits no token. Otherwise keep miscellany with the preceding root.
/// A BOM or declaration fixes the next document's start unambiguously.
pub(super) fn documents(
    fields: impl IntoIterator<Item = Vec<u8>>,
    descriptor: &str,
) -> Result<Vec<Vec<u8>>, Error> {
    if !descriptor
        .strip_prefix("urn:iso:std:iso:20022:tech:xsd:camt.052.001.")
        .is_some_and(|v| v.len() == 2 && v.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Error::Protocol("invalid CAMT report descriptor"));
    }
    let mut bytes = Vec::new();
    let mut field_ends = Vec::new();
    for (index, field) in fields.into_iter().enumerate() {
        if index >= MAX_FIELDS || field.len() > MAX_BYTES - bytes.len() {
            return Err(Error::Protocol("booked CAMT response exceeds export limit"));
        }
        bytes.extend_from_slice(&field);
        field_ends.push(bytes.len());
    }
    if !field_ends.is_empty() && bytes.is_empty() {
        return Err(INVALID_XML);
    }
    let mut rest = std::str::from_utf8(&bytes).map_err(|_| INVALID_XML)?;
    let mut reports = Vec::new();
    while !rest.is_empty() {
        if reports.len() == MAX_DOCUMENTS {
            return Err(Error::Protocol("too many booked CAMT documents"));
        }
        let (report, tail) = rest.split_at(frame_len(rest, bytes.len() - rest.len(), &field_ends)?);
        validate(report, descriptor)?;
        reports.push(report.as_bytes().to_vec());
        rest = tail;
    }
    Ok(reports)
}

/// Recognizes XML whitespace rather than the larger Unicode whitespace class.
fn space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

/// Skips one delimited markup token without interpreting its contents.
fn after<'a>(body: &'a str, terminator: &str) -> Result<&'a str, Error> {
    body.split_once(terminator)
        .map(|(_, rest)| rest)
        .ok_or(INVALID_XML)
}

/// Finds a tag's closing delimiter and bounds attribute duplicate checks.
fn tag_len(tag: &str) -> Result<usize, Error> {
    let mut quote = None;
    let mut attributes = 0;
    for (index, byte) in tag.bytes().enumerate() {
        match (quote, byte) {
            (None, b'>') => return Ok(index + 1),
            (None, b'\'' | b'"') => quote = Some(byte),
            (Some(q), b) if q == b => quote = None,
            (None, b'=') => {
                attributes += 1;
                if attributes > 64 {
                    return Err(Error::Protocol(
                        "too many attributes on booked CAMT element",
                    ));
                }
            }
            _ => {}
        }
    }
    Err(INVALID_XML)
}

/// Consumes one quoted declaration attribute, including its leading space.
fn pseudo_attribute<'a>(input: &mut &'a str, name: &str) -> Option<&'a str> {
    let body = input
        .strip_prefix(space)?
        .trim_start_matches(space)
        .strip_prefix(name)?;
    let body = body
        .trim_start_matches(space)
        .strip_prefix('=')?
        .trim_start_matches(space);
    let quote = body.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (value, rest) = body[1..].split_once(quote)?;
    *input = rest;
    Some(value)
}

/// Checks declaration values that the UTF-8 XML parser leaves uninterpreted.
fn declaration(mut body: &str) -> Result<(), Error> {
    if pseudo_attribute(&mut body, "version") != Some("1.0")
        || pseudo_attribute(&mut body, "encoding").is_some_and(|s| !s.eq_ignore_ascii_case("UTF-8"))
        || pseudo_attribute(&mut body, "standalone").is_some_and(|s| !matches!(s, "yes" | "no"))
        || !body.trim_matches(space).is_empty()
    {
        return Err(Error::Protocol("unsupported booked CAMT XML declaration"));
    }
    Ok(())
}

/// Finds one root and its epilogue in a single forward scan. The XML parser
/// checks well-formedness once, on exactly the resulting slice.
fn frame_len(input: &str, offset: usize, field_ends: &[usize]) -> Result<usize, Error> {
    let mut rest = input.strip_prefix('\u{feff}').unwrap_or(input);
    let initial_len = rest.len();
    let mut depth = 0;
    let mut complete = false;
    let mut boundary = None;
    loop {
        if depth == 0 {
            let start = offset + input.len() - rest.len();
            rest = rest.trim_start_matches(space);
            if complete && boundary.is_none() {
                let i = field_ends.partition_point(|end| *end < start);
                if let Some(&end) = field_ends.get(i)
                    && end <= offset + input.len() - rest.len()
                {
                    boundary = Some(end - offset);
                }
            }
        } else {
            rest = &rest[rest.find('<').ok_or(INVALID_XML)?..];
        }
        if let Some(body) = rest.strip_prefix("<!--") {
            rest = after(body, "-->")?;
        } else if let Some(body) = rest.strip_prefix("<?") {
            let (pi, tail) = body.split_once("?>").ok_or(INVALID_XML)?;
            let target = pi.split(space).next().ok_or(INVALID_XML)?;
            if target.eq_ignore_ascii_case("xml") {
                if complete {
                    break;
                }
                if target != "xml" || rest.len() != initial_len {
                    return Err(INVALID_XML);
                }
                declaration(&pi[target.len()..])?;
            }
            rest = tail;
        } else if complete {
            if rest.starts_with('<')
                && let Some(boundary) = boundary
            {
                return Ok(boundary);
            }
            break;
        } else if let Some(body) = rest.strip_prefix("<![CDATA[") {
            if depth == 0 {
                return Err(INVALID_XML);
            }
            rest = after(body, "]]>")?;
        } else {
            if !rest.starts_with('<') || rest.starts_with("<!") {
                return Err(INVALID_XML);
            }
            let (tag, tail) = rest.split_at(tag_len(rest)?);
            if tag.starts_with("</") {
                if depth == 0 {
                    return Err(INVALID_XML);
                }
                depth -= 1;
            } else if !tag.ends_with("/>") {
                depth += 1;
                if depth > 128 {
                    return Err(Error::Protocol("booked CAMT XML exceeds nesting limit"));
                }
            }
            complete = depth == 0;
            rest = tail;
        }
    }
    Ok(input.len() - rest.len())
}

/// Checks XML syntax and the namespace-qualified account report envelope.
fn validate(report: &str, descriptor: &str) -> Result<(), Error> {
    let xml = Document::parse_with_options(
        report,
        ParsingOptions {
            nodes_limit: 500_000,
            ..Default::default()
        },
    )
    .map_err(|_| INVALID_XML)?;
    let root = xml.root_element();
    let mut children = root.children().filter(Node::is_element);
    let envelope = children.next().ok_or(INVALID_XML)?;
    if !root.has_tag_name((descriptor, "Document"))
        || !envelope.has_tag_name((descriptor, "BkToCstmrAcctRpt"))
        || !envelope
            .children()
            .any(|n| n.has_tag_name((descriptor, "Rpt")))
        || children.next().is_some()
    {
        return Err(Error::Protocol("unexpected booked CAMT report envelope"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{MAX_FIELDS, documents};

    /// Schema used by the synthetic reports.
    const NS: &str = "urn:iso:std:iso:20022:tech:xsd:camt.052.001.08";

    /// Builds a prefixed envelope around synthetic XML content.
    fn report(body: &str) -> String {
        format!(
            "<c:Document xmlns:c='{NS}'><c:BkToCstmrAcctRpt>{body}</c:BkToCstmrAcctRpt></c:Document>"
        )
    }

    /// Exercises lexical boundaries independently of transport boundaries.
    #[test]
    fn preserves_concatenated_documents_across_arbitrary_byte_boundaries() {
        let first = format!(
            "{}<!-- epilogue -->\r\n",
            report("<c:Rpt attr='>'><![CDATA[</c:Document>]]>\u{20ac}</c:Rpt>")
        );
        let second = format!(
            "\u{feff}<?xml version='1.0'?>\n{}",
            report("<?test x?><c:Rpt/>")
        );
        let joined = format!("{first}{second}");
        let expected = vec![first.into_bytes(), second.into_bytes()];
        for size in [1, 7, joined.len()] {
            assert_eq!(
                documents(joined.as_bytes().chunks(size).map(<[u8]>::to_vec), NS)
                    .expect("valid reports"),
                expected
            );
        }
    }

    /// Keeps ambiguous prologue bytes with the field containing the next root.
    #[test]
    fn preserves_separately_framed_reports() {
        let fields = [
            format!("{}\n", report("<c:Rpt/>")).into_bytes(),
            format!(" \n<!--second-->{}", report("<c:Rpt/>")).into_bytes(),
        ];
        assert_eq!(
            documents(fields.clone(), NS).expect("valid reports"),
            fields
        );
    }

    /// Rejects the entire batch if any document is unusable.
    #[test]
    fn rejects_invalid_tail_without_returning_the_valid_prefix() {
        for tail in [
            report("<c:Rpt><a></b></c:Rpt>"),
            report("<Rpt/>"),
            format!(
                "<?xml version='1.0' encoding='UTF-16'?>{}",
                report("<c:Rpt/>")
            ),
            report("<c:Rpt/>").replace(NS, "other"),
            report("<c:Rpt/>").replace("BkToCstmrAcctRpt", "BkToCstmrStmt"),
            format!("<!DOCTYPE Document>{}", report("<c:Rpt/>")),
            "<unfinished>".into(),
            "junk".into(),
        ] {
            assert!(documents([report("<c:Rpt/>").into_bytes(), tail.into_bytes()], NS).is_err());
        }
    }

    /// Caps both structural and transport overhead.
    #[test]
    fn bounds_fragment_count_and_depth() {
        let fields = std::iter::once(report("<c:Rpt/>").into_bytes())
            .chain(std::iter::repeat_with(Vec::new).take(MAX_FIELDS));
        assert!(documents(fields, NS).is_err());
        let nested = format!("<c:Rpt>{}{}</c:Rpt>", "<n>".repeat(128), "</n>".repeat(128));
        assert!(documents([report(&nested).into_bytes()], NS).is_err());
    }
}
