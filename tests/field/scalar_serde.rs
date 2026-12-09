//! Compares shared field Serde representations with the generated top-up codec.

use finster::{
    field::{Amount, Bic, CountryCode, Decimal, Iban},
    parse_message,
    schema::layouts::Hkppd2,
    segments::Segment,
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

/// Frames a body for the independent generated codec.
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
fn shared_field_wire_parity() {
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
        let legacy = segment.decode_as::<Hkppd2>().expect("legacy fields");
        let account = &legacy.kontoverbindung_international;
        let bank = account.kreditinstitutskennung.as_ref().expect("bank");
        let old_body: Body = (
            (
                account.iban.clone().expect("IBAN"),
                account.bic.clone().expect("BIC"),
                account.konto_depotnummer.clone(),
                account.unterkontomerkmal.clone(),
                bank.country,
                bank.code.clone().expect("bank code"),
            ),
            legacy.mobilfunkprovider,
            legacy.mobilfunknummer.clone(),
            legacy.ladebetrag_prepaid,
        );
        assert_eq!(old_body, expected);
        assert_eq!(from_body::<Body>(&segment), Ok(expected.clone()));
        let body = to_body(&expected).expect("serialize fields");
        assert_eq!(body, literal);
        let mut old_wire = Vec::new();
        Segment::new(1, legacy)
            .write_to(&mut MessageWriter::new(&mut old_wire))
            .expect("legacy encode");
        assert_eq!(frame(&body), old_wire);
    }
}

/// Requires both decoders to reject the same malformed field at its wire position.
fn rejects(body: &[u8]) {
    let segment = parsed(body);
    assert!(
        segment.decode_as::<Hkppd2>().is_err(),
        "legacy accepted {body:?}"
    );
    assert!(
        from_body::<Body>(&segment).is_err(),
        "Serde accepted {body:?}"
    );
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
