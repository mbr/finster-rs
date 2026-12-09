//! Independent wire fixtures for the version-four tax-exemption inquiry.

use finster::{
    business::{Error, encode, frd::Hkfrd4},
    field::BankId,
    parse_message,
    schema::layouts::Hkfrd2,
    segments::DecodeError,
    serde::{de::from_body, ser::to_body},
};

/// Parses one literal wire fixture before applying the business layout.
fn decode(wire: &[u8]) -> Result<Hkfrd4, DecodeError<Error>> {
    let segments = parse_message(wire).expect("lexically valid fixture");
    segments[0].decode_as()
}

/// Checks positional padding, escaped Latin-1 text and a year-shaped token.
#[test]
fn independent_typed_and_wire_fixtures_agree() {
    let wire = b"HKFRD:3:4+280:10020030+99+N+00?+ab\xe4+9999++2021++2024++++++2025'";
    let body = Hkfrd4 {
        bank: Some(BankId {
            country: "280".parse().expect("country"),
            code: Some("10020030".into()),
        }),
        institution: Some(99),
        all_institutions: Some(false),
        account: Some("00+ab\u{e4}".into()),
        max_entries: Some(9999),
        years: [
            None,
            Some(2021),
            None,
            Some(2024),
            None,
            None,
            None,
            None,
            None,
        ],
        continuation: Some("2025".into()),
    };
    assert_eq!(decode(wire).expect("valid request"), body);
    assert_eq!(encode(&body, 3, None).expect("encode"), wire);
    let all = Hkfrd4::default();
    assert_eq!(decode(b"HKFRD:3:4'").expect("no filters"), all);
    assert_eq!(
        decode(b"HKFRD:3:4+++++++++++++++'").expect("empty filters"),
        all
    );
    assert_eq!(encode(&all, 3, None).expect("encode"), b"HKFRD:3:4'");
    let years = decode(b"HKFRD:3:4++++++2001+2002+2003+2004+2005+2006+2007+2008+2009'")
        .expect("nine years without token");
    assert_eq!(
        years.years,
        [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2008, 2009].map(Some)
    );
    assert_eq!(years.continuation, None);
}

/// Compares both decoders and the exact canonical body from each encoder.
#[test]
fn serde_matches_legacy_layout() {
    for wire in [
        &b"HKFRD:3:4+280:10020030+99+N+00?+ab\xe4+9999++2021++2024++++++2025'"[..],
        b"HKFRD:3:4'",
        b"HKFRD:3:4+++++++++++++++'",
        b"HKFRD:3:4+840:+0+J'",
        b"HKFRD:3:4++++++2001+2002+2003+2004+2005+2006+2007+2008+2009'",
    ] {
        let parsed = parse_message(wire).expect("wire");
        let old = decode(wire).expect("valid legacy body");
        let new = from_body::<Hkfrd4>(&parsed[0]).expect("valid serde body");
        assert_eq!(new, old);
        let encoded = encode(&old, 3, None).expect("legacy encoding");
        let body = encoded
            .strip_prefix(b"HKFRD:3:4")
            .and_then(|b| b.strip_suffix(b"'"))
            .expect("segment framing");
        assert_eq!(to_body(&new).expect("serde encoding"), body);
    }
}

/// Uses an older generated layout's bank identifier in a handwritten request.
#[test]
fn shares_bank_identifier_across_layouts() {
    let segments = parse_message(b"HKFRD:3:2+040:12345'").expect("wire");
    let generated = segments[0].decode_as::<Hkfrd2>().expect("HKFRD:2");
    let request = Hkfrd4 {
        bank: generated.kreditinstitutskennung,
        ..Hkfrd4::default()
    };
    assert_eq!(
        encode(&request, 3, None).expect("HKFRD:4"),
        b"HKFRD:3:4+040:12345'"
    );
}

/// Rejects guesses about omitted repeat slots and invalid local constraints.
#[test]
fn malformed_requests_are_not_reinterpreted() {
    for wire in [
        &b"HKFRD:1:4++++++2024+resume'"[..],
        b"HKFRD:1:4++++++2024++20X5'",
        b"HKFRD:1:4++++++2024++10000'",
        b"HKFRD:1:4++++++0999'",
        b"HKFRD:1:4++++++++++++++++'",
        b"HKFRD:1:4++00'",
        b"HKFRD:1:4++100'",
        b"HKFRD:1:4+++Y'",
        b"HKFRD:1:4+++++0'",
        b"HKFRD:1:4+++++10000'",
        b"HKFRD:1:4+280'",
        b"HKFRD:1:4+056:123'",
        b"HKFRD:1:4+280:12345678:9'",
        b"HKFRD:1:4+:12345678'",
        b"HKFRD:1:4+@3@840'",
        b"HKFRD:1:4++++ padded'",
        b"HKFRD:1:4++++++@0@'",
        b"HKFRD:1:4++++a:b'",
        b"HKFRD:1:4++++@1@1'",
        b"HKFRD:1:4:2'",
        b"HKFRD:1:3'",
        b"HIFRD:1:4'",
    ] {
        assert!(decode(wire).is_err(), "{wire:?}");
        let parsed = parse_message(wire).expect("wire");
        assert!(parsed[0].decode_serde_as::<Hkfrd4>().is_err(), "{wire:?}");
    }
}

/// Refuses typed values which would truncate, shift, or silently change fields.
#[test]
fn encoder_refuses_unrepresentable_requests() {
    for body in [
        Hkfrd4 {
            years: [None, None, Some(10000), None, None, None, None, None, None],
            ..Hkfrd4::default()
        },
        Hkfrd4 {
            max_entries: Some(0),
            ..Hkfrd4::default()
        },
        Hkfrd4 {
            account: Some("x".repeat(31)),
            ..Hkfrd4::default()
        },
        Hkfrd4 {
            continuation: Some("\u{100}".into()),
            ..Hkfrd4::default()
        },
        Hkfrd4 {
            continuation: Some(String::new()),
            ..Hkfrd4::default()
        },
    ] {
        assert!(encode(&body, 1, None).is_err());
        assert!(to_body(&body).is_err());
    }
    let empty = Hkfrd4::default();
    assert!(encode(&empty, 0, None).is_err());
    assert!(encode(&empty, 1, Some(1)).is_err());
}
