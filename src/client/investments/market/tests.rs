//! Fixtures for reference searches and identifier grouping.

use super::{InstrumentMatch, InstrumentReference, Pages, ReferenceSearch, Region, accept_page};
use crate::{
    dialog::request::ResponseSegments,
    segments::hi::{Hirms2, Hiwpr3, Hiwprs3},
    wire::{parse_message, writer::MessageWriter},
};

/// Exact group and venue membership remain in force across continuation pages.
#[test]
fn search_checks_bank_groups_and_venue_tokens_and_preserves_filters_on_resume() {
    let p = parse_message(b"HIWPRS:5:3:3+1+1+0+J:J:N:J:XETR;XFRA:Shares'").expect("parameters")[0]
        .decode_as::<Hiwprs3>()
        .expect("search parameters")
        .parameter_wertpapierreferenznummern;
    let mut search = ReferenceSearch {
        name: Some("A+B".into()),
        region: Region::Foreign,
        groups: vec!["Shares".into()],
        new_issues_only: true,
        venue: Some("XETR".into()),
        page_size: Some(5),
        ..Default::default()
    };
    search.validate(&p).expect("allowed search");
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes)
        .write_payload(4, None, &search.page(Some("p:q".into())))
        .expect("continued search");
    assert_eq!(bytes, b"HKWPR:4:3+A?+B+2+Shares+N+J+XETR+5+p?:q'");
    search.venue = Some("ETR".into());
    assert!(search.validate(&p).is_err());
    search.venue = None;
    search.standard_offers_only = true;
    assert!(search.validate(&p).is_err());
    search.standard_offers_only = false;
    search.groups.push("Bonds".into());
    assert!(search.validate(&p).is_err());
}

/// Missing results cannot masquerade as either completion or a fresh page.
#[test]
fn repeated_cursor_is_not_a_new_page_and_empty_results_need_explicit_feedback() {
    let mut segments =
        parse_message(b"HIRMS:4:2:3+3040::More:a?:b'HIWPR:5:3:3+Example+J+J+N+2:123456'")
            .expect("first page");
    let feedback = segments
        .remove(0)
        .decode_as::<Hirms2>()
        .expect("continuation feedback");
    let response = ResponseSegments {
        data: segments,
        codes: feedback.entries.into_iter().map(Into::into).collect(),
    };
    let mut state = Pages::default();
    let mut items = Vec::<InstrumentMatch>::new();
    assert_eq!(
        accept_page::<Hiwpr3, _>(&mut state, &response, &mut items)
            .expect("first page")
            .as_deref(),
        Some("a:b")
    );
    assert!(accept_page::<Hiwpr3, _>(&mut state, &response, &mut items).is_err());
    assert_eq!(items.len(), 1);
    let mut empty = ResponseSegments::new();
    assert!(accept_page::<Hiwpr3, _>(&mut state, &empty, &mut items).is_err());
    empty.codes.push(crate::dialog::request::ResponseCode::new(
        "3010".into(),
        "No matches".into(),
    ));
    assert_eq!(
        accept_page::<Hiwpr3, _>(&mut state, &empty, &mut items).expect("explicit end"),
        None
    );
}

/// Distinct identifiers and follow-up availability stay attached to one match.
#[test]
fn repeated_references_belong_to_one_instrument() {
    let row = parse_message(b"HIWPR:6:3:4+Example+J+N+J+1:DE0001234567+2:123456'").expect("match")
        [0]
    .decode_as::<Hiwpr3>()
    .expect("reference record");
    assert_eq!(
        InstrumentMatch::try_from(row).expect("instrument"),
        InstrumentMatch {
            name: "Example".into(),
            identifiers: vec![
                InstrumentReference::Isin("DE0001234567".into()),
                InstrumentReference::Wkn("123456".into())
            ],
            has_master_data: true,
            has_quotes: false,
            has_information: true
        }
    );
}
