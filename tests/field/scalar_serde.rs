//! Checks shared fields against literal top-up request fixtures.

use finster::{
    field::{Amount, Bic, CountryCode, Decimal, Iban},
    parse_message,
    schema::layouts::Hkppd2,
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Positional top-up fixture with a fully identified account and a required amount.
type Body = (
    (
        Iban,
        Bic,
        Option<String>,
        Option<String>,
        CountryCode,
        String,
    ),
    u64,
    String,
    Amount,
);

/// Frames a top-up fixture.
fn frame(body: &[u8]) -> Vec<u8> {
    [b"HKPPD:1:2".as_slice(), body, b"'"].concat()
}

/// Parses a single syntactically valid segment, retaining binary markers.
fn parsed(body: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(&frame(body))
        .expect("wire syntax")
        .try_into()
        .expect("one segment");
    segment
}

/// Checks exact bytes and typed values, including Latin-1 escapes and decimal limits.
#[test]
fn shared_fields_in_top_up_request() {
    for (wire, value, currency) in [
        (
            b"0,0000000000001:ZZZ".as_slice(),
            Decimal::from_parts(1, 13),
            "ZZZ",
        ),
        (
            b"99999999999999,:EUR",
            Decimal::from_parts(99_999_999_999_999, 0),
            "EUR",
        ),
        (b"0,:USD", Decimal::from_parts(0, 0), "USD"),
    ] {
        let literal = [b"+\xe4?+DE:B?:??C:::004:0012+3+01234+".as_slice(), wire].concat();
        let expected: Body = (
            (
                "\u{e4}+DE".parse().expect("IBAN"),
                "B:?C".parse().expect("BIC"),
                None,
                None,
                "004".parse().expect("country"),
                "0012".into(),
            ),
            3,
            "01234".into(),
            Amount {
                value: value.expect("decimal"),
                currency: currency.parse().expect("currency"),
            },
        );
        let segment = parsed(&literal);
        assert_eq!(to_body(&expected).expect("serialize fields"), literal);
        let request = segment.decode_as::<Hkppd2>().expect("top-up request");
        assert_eq!(request.ladebetrag_prepaid, expected.3);
        assert_eq!(from_body::<Body>(&segment), Ok(expected));
        let mut encoded = Vec::new();
        MessageWriter::new(&mut encoded)
            .write_payload(1, None, &request)
            .expect("write top-up request");
        assert_eq!(encoded, frame(&literal));
    }
}

/// Rejects malformed fields in both the domain tuple and the enclosing layout.
fn rejects(body: &[u8]) {
    let segment = parsed(body);
    assert!(segment.decode_as::<Hkppd2>().is_err());
    assert!(from_body::<Body>(&segment).is_err());
}

/// Rejects invalid magnitudes, currency spellings, framing and group arity.
#[test]
fn malformed_amounts() {
    for amount in [
        b"1:EUR".as_slice(),
        b",1:EUR",
        b"01,:EUR",
        b"1,0:EUR",
        b"-1,:EUR",
        b"1,\xe4:EUR",
        b"100000000000000,:EUR",
        b"0,:EU",
        b"0,:EURO",
        b"0,:eur",
        b"0,:EU1",
        b"@2@0,:EUR",
        b"0,:@3@EUR",
        b"0,",
        b":EUR",
        b"0,:EUR:X",
        b"0,+EUR",
    ] {
        rejects(&[b"+DE:BIC:::004:0012+3+01234+".as_slice(), amount].concat());
    }
}

/// Rejects overlength, padding, non-text framing and malformed country codes.
#[test]
fn malformed_identifiers_and_countries() {
    for account in [
        b"12345678901234567890123456789012345:B:::004:1".as_slice(),
        b"DE:123456789012:::004:1",
        b" DE:B:::004:1",
        b"DE:B :::004:1",
        b"D\x01:B:::004:1",
        b"DE:B\x01:::004:1",
        b"@2@DE:B:::004:1",
        b"DE:@1@B:::004:1",
        b"DE:B:::04:1",
        b"DE:B:::0004:1",
        b"DE:B:::0a4:1",
        b"DE:B:::@3@004:1",
    ] {
        rejects(&[b"+".as_slice(), account, b"+3+01234+0,:EUR"].concat());
    }
}
