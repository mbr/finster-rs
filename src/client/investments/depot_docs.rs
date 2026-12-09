//! Reads the FinTS SRG 1998 securities profiles (Finanzdatenformate C.4/C.5).
//!
//! The page readers consume one terminated SWIFT text page, not a FIN envelope.
//! The document readers handle consecutive pages and statements. Reassemble
//! byte-level transport fragments in delivery order before calling either.
//! LF and CRLF, with or without the initial newline, are accepted. Text is
//! interpreted as ISO-8859-1; the source bytes are not recoded.
//!
//! This is a projection of the two FinTS profiles, not a general SWIFT reader.
//! It rejects unknown sequences, field options, qualifiers and ambiguous
//! singletons rather than guessing. Bank narratives remain text: their local
//! codes are not interpreted. Both profiles expect the `23G:NEWM` function
//! shown in the examples. Field order within a scope, identifier checksums
//! and portfolio valuation arithmetic are not validated.
//! Positions and transactions retain wire order and are never netted by ISIN.
//! Do not treat a page total as the value of a multi-page portfolio.

use jiff::civil::{Date, Time};
use syntax::{Field, Sequence};
use values::{decimal, instrument, money, timestamp};

use crate::field::{CurrencyCode, Decimal};

pub mod holdings;
mod syntax;
#[cfg(test)]
mod tests;
pub mod transactions;
mod values;

/// Describes malformed or unsupported data without echoing customer data.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ParseError {
    /// A named structural or field constraint was not met.
    #[error("invalid or unsupported securities statement: {0}")]
    Invalid(&'static str),
}

/// Identifies a security without conflating its two identifier namespaces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instrument {
    /// International identifier, when reported.
    pub isin: Option<String>,
    /// German security identifier, when reported.
    pub wkn: Option<String>,
    /// Remaining designation lines, joined with LF.
    pub description: String,
}

/// An exact signed amount; currency is never inferred from another field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedMoney {
    /// Whether the wire amount carries the `N` sign.
    pub negative: bool,
    /// Currency of this amount.
    pub currency: CurrencyCode,
    /// Unsigned magnitude.
    pub value: Decimal,
}

/// A local civil date with the precision actually supplied by the bank.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StatementTime {
    /// Calendar date.
    pub date: Date,
    /// Time of day, absent on date-only fields.
    pub time: Option<Time>,
}

/// The observation time or reporting interval from `GENL`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportingPeriod {
    /// Holdings as of the given time.
    AsOf(StatementTime),
    /// Transactions for the reported date or date-time range.
    Range(StatementTime, StatementTime),
}

/// Statement pagination independent of the FinTS continuation token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Continuation {
    /// The entire statement occupies one page.
    Only,
    /// Further pages follow.
    More,
    /// Final page of a multi-page statement.
    Last,
}

/// One independently framed page; an individual `LAST` page is not a statement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatementPage<T> {
    /// Exact input including delimiters and the original character encoding.
    pub original: Vec<u8>,
    /// One-based `28E` page number.
    pub number: u32,
    /// Bank's continuation indicator.
    pub continuation: Continuation,
    /// Optional `13A` statement number, retaining leading zeros.
    pub statement_number: Option<String>,
    /// `97A` safekeeping account in its reported `BLZ/account` form.
    pub account: String,
    /// Date or interval reported by the bank.
    pub period: ReportingPeriod,
    /// Optional statement preparation time.
    pub prepared: Option<StatementTime>,
    /// Records in this page only.
    pub records: Vec<T>,
    /// `ADDINFO/HOLP` page total for valued holdings, if reported.
    pub page_total: Option<SignedMoney>,
}

/// Checks page order, boundaries and reported statement identity, not totals.
///
/// Supply pages from one inquiry in arrival order. Matching optional IDs do
/// not prove identity across unrelated inquiries; `SEME//NONREF` is not an ID.
pub fn validate_complete<T>(pages: &[StatementPage<T>]) -> Result<(), ParseError> {
    let first = pages.first().ok_or(ParseError::Invalid("empty page set"))?;
    for (i, p) in pages.iter().enumerate() {
        let expected = if pages.len() == 1 {
            Continuation::Only
        } else if i + 1 == pages.len() {
            Continuation::Last
        } else {
            Continuation::More
        };
        if p.number as usize != i + 1
            || p.continuation != expected
            || p.account != first.account
            || p.period != first.period
            || p.statement_number != first.statement_number
        {
            return Err(ParseError::Invalid("inconsistent page set"));
        }
    }
    Ok(())
}

/// Reads one SRG 1998 statement-of-holdings page.
pub fn parse_mt535(input: &[u8]) -> Result<StatementPage<holdings::Position>, ParseError> {
    parse_page(input, Kind::Holdings, holdings::parse)
}

/// Reads one SRG 1998 statement-of-transactions page.
pub fn parse_mt536(input: &[u8]) -> Result<StatementPage<transactions::Transaction>, ParseError> {
    parse_page(input, Kind::Transactions, transactions::parse)
}

/// Reads complete consecutive holdings statements from assembled document bytes.
///
/// Preserves page boundaries, order and all bytes; does not merge positions.
pub fn parse_holdings_document(
    input: &[u8],
) -> Result<Vec<StatementPage<holdings::Position>>, ParseError> {
    parse_document(input, parse_mt535)
}

/// Reads complete consecutive transaction statements, possibly across accounts.
///
/// An account or period change is only allowed between complete statements.
pub fn parse_transactions_document(
    input: &[u8],
) -> Result<Vec<StatementPage<transactions::Transaction>>, ParseError> {
    parse_document(input, parse_mt536)
}

/// Recognizes only whole terminator lines, validating each completed page set.
fn parse_document<T>(
    input: &[u8],
    parse: fn(&[u8]) -> Result<StatementPage<T>, ParseError>,
) -> Result<Vec<StatementPage<T>>, ParseError> {
    let mut pages = Vec::new();
    let mut set_start = 0;
    let mut page_start = 0;
    let mut offset = 0;
    for line in input.split_inclusive(|&b| b == b'\n') {
        let line_start = offset;
        offset += line.len();
        if !matches!(line, b"-" | b"-\r\n" | b"-\n") {
            continue;
        }
        // In the specified framing the newline after '-' opens the next page.
        // Also accept a trailing newline before another page's initial newline.
        let end = if offset == input.len()
            || input[offset..].starts_with(b"\r\n")
            || input[offset..].starts_with(b"\n")
        {
            offset
        } else {
            line_start + 1
        };
        let page = parse(&input[page_start..end])?;
        let closes_set = page.continuation != Continuation::More;
        pages.push(page);
        if closes_set {
            validate_complete(&pages[set_start..])?;
            set_start = pages.len();
        }
        page_start = end;
    }
    if pages.is_empty() || page_start != input.len() || set_start != pages.len() {
        return Err(ParseError::Invalid("incomplete document"));
    }
    Ok(pages)
}

/// Selects the profile before interpreting any sequence.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    /// A snapshot of positions.
    Holdings,
    /// Movements over a reporting interval.
    Transactions,
}

/// Checks the general information and maps each sibling FIN independently.
fn parse_page<T>(
    input: &[u8],
    kind: Kind,
    record: fn(&Sequence) -> Result<T, ParseError>,
) -> Result<StatementPage<T>, ParseError> {
    let seqs = syntax::sequences(input)?;
    let (header, mut body) = seqs
        .split_first()
        .ok_or(ParseError::Invalid("missing GENL"))?;
    if header.name != "GENL"
        || !header.children.is_empty()
        || header.one("20C")? != ":SEME//NONREF"
        || header.one("23G")? != "NEWM"
    {
        return Err(ParseError::Invalid("GENL"));
    }
    let (number, indicator) = header
        .one("28E")?
        .split_once('/')
        .ok_or(ParseError::Invalid("28E"))?;
    if number.len() > 5 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::Invalid("page number"));
    }
    let number = number
        .parse::<u32>()
        .map_err(|_| ParseError::Invalid("page number"))?;
    let continuation = match indicator {
        "ONLY" if number == 1 => Continuation::Only,
        "MORE" if number > 0 => Continuation::More,
        "LAST" if number > 1 => Continuation::Last,
        _ => return Err(ParseError::Invalid("page indicator")),
    };
    let account = header
        .one("97A")?
        .strip_prefix(":SAFE//")
        .filter(|s| {
            !s.contains('\n')
                && s.split_once('/').is_some_and(|(bank, no)| {
                    bank.len() == 8 && bank.bytes().all(|b| b.is_ascii_digit()) && !no.is_empty()
                })
        })
        .ok_or(ParseError::Invalid("safekeeping account"))?
        .to_owned();
    let active = match header.one("17B")? {
        ":ACTI//Y" => true,
        ":ACTI//N" => false,
        _ => return Err(ParseError::Invalid("activity flag")),
    };
    let mut statement_number = None;
    let mut prepared = None;
    let mut period = None;
    for Field { tag, value } in &header.fields {
        match tag.as_str() {
            "28E" | "20C" | "23G" | "97A" | "17B" => {}
            "13A" if statement_number.is_none() => {
                statement_number = Some(
                    value
                        .strip_prefix(":STAT//")
                        .filter(|s| s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
                        .ok_or(ParseError::Invalid("13A"))?
                        .to_owned(),
                );
            }
            "22F" if kind == Kind::Holdings && value == ":STTY//CUST" => {}
            "98A" | "98C" if value.starts_with(":PREP//") && prepared.is_none() => {
                prepared = Some(timestamp(&value[7..], tag == "98C")?)
            }
            "98A" | "98C" if kind == Kind::Holdings && period.is_none() => {
                period = Some(ReportingPeriod::AsOf(timestamp(
                    value
                        .strip_prefix(":STAT//")
                        .ok_or(ParseError::Invalid("statement date"))?,
                    tag == "98C",
                )?));
            }
            "69A" | "69B" if kind == Kind::Transactions && period.is_none() => {
                let (from, to) = value
                    .strip_prefix(":STAT//")
                    .and_then(|s| s.split_once('/'))
                    .ok_or(ParseError::Invalid("statement period"))?;
                let (from, to) = (timestamp(from, tag == "69B")?, timestamp(to, tag == "69B")?);
                if from > to {
                    return Err(ParseError::Invalid("reversed statement period"));
                }
                period = Some(ReportingPeriod::Range(from, to));
            }
            _ => return Err(ParseError::Invalid("unexpected or repeated GENL field")),
        }
    }
    let period = period.ok_or(ParseError::Invalid("missing reporting period"))?;
    let mut page_total = None;
    if kind == Kind::Holdings {
        header.one("22F")?;
        if let Some((total, rest)) = body.split_last()
            && total.name == "ADDINFO"
        {
            if !total.children.is_empty() || total.fields.len() != 1 {
                return Err(ParseError::Invalid("ADDINFO"));
            }
            page_total = Some(money(
                total
                    .one("19A")?
                    .strip_prefix(":HOLP//")
                    .ok_or(ParseError::Invalid("page total"))?,
            )?);
            body = rest;
        }
    }
    if active == body.is_empty() {
        return Err(ParseError::Invalid("activity disagrees with FIN sequences"));
    }
    let records = body
        .iter()
        .map(|fin| {
            if fin.name == "FIN" {
                record(fin)
            } else {
                Err(ParseError::Invalid("unexpected top-level sequence"))
            }
        })
        .collect::<Result<_, _>>()?;
    Ok(StatementPage {
        original: input.to_vec(),
        number,
        continuation,
        statement_number,
        account,
        period,
        prepared,
        records,
        page_total,
    })
}
