//! Page framing, profile selection and completeness tests using synthetic accounts.

use super::{
    Continuation, parse_holdings_document, parse_mt535, parse_mt536, parse_transactions_document,
    validate_complete,
};

/// Holdings example including sub-balances and a page valuation.
const HOLDINGS: &str = include_str!("fixtures/holdings.mt535");
/// Example containing both unit and nominal bookings.
const TRANSACTIONS: &str = include_str!("fixtures/transactions.mt536");

/// Constructs a page with the profile's leading CRLF and final hyphen.
fn framed(input: &str, indicator: &str) -> Vec<u8> {
    format!(
        "\r\n{}",
        input
            .trim_end_matches('\n')
            .replace("1/ONLY", indicator)
            .replace('\n', "\r\n")
    )
    .into_bytes()
}

/// Reassembles statement sets without conflating bank accounts or recoding text.
#[test]
fn consecutive_statements_preserve_page_bytes() {
    let mut first = framed(TRANSACTIONS, "1/MORE");
    let offset = first
        .windows(10)
        .position(|s| s == b"Mustermann")
        .expect("fixture description");
    first[offset + 1] = 0xfc;
    let second = framed(TRANSACTIONS, "2/LAST");
    let third = framed(&TRANSACTIONS.replace("/1234567", "/7654321"), "1/ONLY");
    let wire = [first.as_slice(), &second, &third].concat();
    let pages = parse_transactions_document(&wire).expect("two statements in one stream");
    let [a, b, c] = pages.as_slice() else {
        panic!("expected three pages")
    };
    assert_eq!(a.original, first);
    assert_eq!(b.original, second);
    assert_eq!(c.original, third);
    assert!(
        a.records[0]
            .instrument
            .description
            .starts_with("M\u{fc}stermann")
    );
    assert_eq!(b.continuation, Continuation::Last);
    assert_ne!(b.account, c.account);
    assert!(parse_mt536(&wire).is_err());
}

/// Refuses incomplete, interleaved or discontinuous page streams.
#[test]
fn last_page_does_not_imply_completeness() {
    let first = framed(HOLDINGS, "1/MORE");
    let last = framed(HOLDINGS, "2/LAST");
    let page = parse_mt535(&last).expect("independent final page");
    assert!(validate_complete(&[page]).is_err());
    for input in [
        first.clone(),
        last.clone(),
        [first.clone(), framed(HOLDINGS, "3/LAST")].concat(),
        [
            first.clone(),
            framed(&HOLDINGS.replace("/1234567", "/7654321"), "2/LAST"),
        ]
        .concat(),
        [last.clone(), first.clone()].concat(),
        [first.clone(), first, last].concat(),
    ] {
        assert!(parse_holdings_document(&input).is_err());
    }
}

/// Distinguishes an explicit inactive statement from damaged or wrong-profile data.
#[test]
fn requires_complete_page_and_matching_profile() {
    let header = HOLDINGS.split_once(":16R:FIN").expect("fixture body").0;
    let empty = format!("{}-", header.replace(":ACTI//Y", ":ACTI//N"));
    let page = parse_mt535(empty.as_bytes()).expect("inactive statement");
    assert!(page.records.is_empty());
    assert!(parse_mt536(empty.as_bytes()).is_err());
    for malformed in [
        format!("{header}-"),
        HOLDINGS.replace(":16S:SUBBAL", ":16S:FIN"),
        HOLDINGS.trim_end_matches("-\n").to_owned(),
        empty.replace("19990529", "19990229"),
        empty.replace(":17B::ACTI//N", ":17B::ACTI//N\n:17B::ACTI//N"),
    ] {
        assert!(parse_mt535(malformed.as_bytes()).is_err());
    }
}
