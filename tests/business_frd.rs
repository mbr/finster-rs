//! Independent wire fixtures for the version-four tax-exemption inquiry.

use finster::{
    business::{Error, frd::Body},
    field::BankId,
    parse_message,
    schema::{Body as Generated, layouts::HkfrdV2},
};

/// Parses one literal wire fixture before applying the business layout.
fn decode(wire: &[u8]) -> Result<Body, Error> {
    let segments = parse_message(wire).expect("lexically valid fixture");
    Body::decode(&segments[0])
}

/// Checks positional padding, escaped Latin-1 text and a year-shaped token.
#[test]
fn independent_typed_and_wire_fixtures_agree() {
    let wire = b"HKFRD:3:4+280:10020030+99+N+00?+ab\xe4+9999++2021++2024++++++2025'";
    let body = Body {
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
    assert_eq!(decode(wire), Ok(body.clone()));
    assert_eq!(body.encode(3, None).expect("encode"), wire);
    let all = Body::default();
    assert_eq!(decode(b"HKFRD:3:4'"), Ok(all.clone()));
    assert_eq!(decode(b"HKFRD:3:4+++++++++++++++'"), Ok(all.clone()));
    assert_eq!(all.encode(3, None).expect("encode"), b"HKFRD:3:4'");
    let years = decode(b"HKFRD:3:4++++++2001+2002+2003+2004+2005+2006+2007+2008+2009'")
        .expect("nine years without token");
    assert_eq!(
        years.years,
        [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2008, 2009].map(Some)
    );
    assert_eq!(years.continuation, None);
}

/// Uses an older generated layout's bank identifier in a handwritten request.
#[test]
fn shares_bank_identifier_across_layouts() {
    let segments = parse_message(b"HKFRD:3:2+040:12345'").expect("wire");
    let generated = Generated::decode(&segments[0])
        .expect("layout")
        .expect("registered");
    let request = Body {
        bank: generated
            .get::<HkfrdV2>()
            .expect("HKFRD:2")
            .kreditinstitutskennung
            .clone(),
        ..Body::default()
    };
    assert_eq!(
        request.encode(3, None).expect("HKFRD:4"),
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
        b"HKFRD:1:4++++a:b'",
        b"HKFRD:1:4++++@1@1'",
        b"HKFRD:1:4:2'",
        b"HKFRD:1:3'",
        b"HIFRD:1:4'",
    ] {
        assert!(decode(wire).is_err(), "{wire:?}");
    }
}

/// Refuses typed values which would truncate, shift, or silently change fields.
#[test]
fn encoder_refuses_unrepresentable_requests() {
    for body in [
        Body {
            years: [None, None, Some(10000), None, None, None, None, None, None],
            ..Body::default()
        },
        Body {
            max_entries: Some(0),
            ..Body::default()
        },
        Body {
            account: Some("x".repeat(31)),
            ..Body::default()
        },
        Body {
            continuation: Some("\u{100}".into()),
            ..Body::default()
        },
        Body {
            continuation: Some(String::new()),
            ..Body::default()
        },
    ] {
        assert!(body.encode(1, None).is_err());
    }
    assert!(Body::default().encode(0, None).is_err());
    assert!(Body::default().encode(1, Some(1)).is_err());
}
