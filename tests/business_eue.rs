//! Independent wire fixtures for euro express transfer parameters.

use finster::{
    business::{
        self, Error,
        eue::{Destination, Handbook, Hieues2},
    },
    field::{
        Amount,
        job::{JobParameters, SecurityClass},
    },
    parse_message,
    segments::DecodeError,
    serde::ser::to_body,
    wire::writer::WriteError,
};

/// Parses the fixture without discarding binary framing.
fn decode(wire: &str) -> Result<Hieues2, DecodeError<Error>> {
    let segments = parse_message(wire.as_bytes()).expect("lexical fixture");
    segments[0].decode_as()
}

/// The first edition has destinations in slots one and three; the second has none.
fn wire() -> String {
    format!(
        "HIEUES:5:2:3+999+3+4+2006:12:12500,:V;W:10;11;12:2:GB;GBP;10000,::FR{}:2009:0:0,{}'",
        ":".repeat(96),
        ":".repeat(102)
    )
}

/// Constructs the semantics without obtaining them from the decoder.
fn expected() -> Hieues2 {
    Hieues2 {
        job: JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation)
            .expect("valid limits"),
        handbooks: vec![
            Handbook {
                year: 2006,
                max_transfer_records: 12,
                reporting_threshold: "12500,".parse().expect("threshold"),
                reporting_records: vec!["V".into(), "W".into()],
                instruction_keys: vec!["10".into(), "11".into(), "12".into()],
                max_instruction_keys: Some(2),
                destinations: vec![
                    Some(Destination {
                        country: "GB".into(),
                        limit: Some(Amount {
                            currency: "GBP".parse().expect("currency"),
                            value: "10000,".parse().expect("ceiling"),
                        }),
                    }),
                    None,
                    Some(Destination {
                        country: "FR".into(),
                        limit: None,
                    }),
                ],
            },
            Handbook {
                year: 2009,
                max_transfer_records: 0,
                reporting_threshold: "0,".parse().expect("zero"),
                reporting_records: vec![],
                instruction_keys: vec![],
                max_instruction_keys: None,
                destinations: vec![],
            },
        ],
    }
}

/// Serializes a payload under its registered header with a customer reference.
fn encode(payload: &Hieues2) -> Result<Vec<u8>, WriteError> {
    business::encode(payload, 5, Some(3))
}

#[test]
fn repeated_handbooks_have_exact_boundaries() {
    assert!(business::encode(&expected(), 5, None).is_err());
    assert_eq!(decode(&wire()).expect("valid fixture"), expected());
    let fixture = wire();
    let segments = parse_message(fixture.as_bytes()).expect("lexical fixture");
    assert_eq!(
        segments[0]
            .decode_serde_as::<Hieues2>()
            .expect("serde decode"),
        expected()
    );
    assert_eq!(
        to_body(&expected()).expect("serde encode"),
        fixture
            .strip_prefix("HIEUES:5:2:3")
            .and_then(|s| s.strip_suffix('\''))
            .expect("fixture body")
            .as_bytes()
    );
    assert_eq!(
        encode(&expected()).expect("serialize parameters"),
        wire().as_bytes()
    );
}

/// Counts unescaped Latin-1 characters, not UTF-8 bytes or wire escapes.
#[test]
fn handbook_list_at_latin1_width_limit() {
    let mut body = expected();
    body.handbooks[0].reporting_records = vec!["\u{e4}".repeat(14), "+".into()];
    let legacy = encode(&body).expect("sixteen Latin-1 characters");
    let payload = legacy
        .strip_prefix(b"HIEUES:5:2:3")
        .and_then(|s| s.strip_suffix(b"'"))
        .expect("framed body");
    assert_eq!(to_body(&body).expect("serde encode"), payload);
    let segment = &parse_message(&legacy).expect("valid segment")[0];
    assert_eq!(segment.decode_as::<Hieues2>().expect("legacy decode"), body);
    assert_eq!(
        segment.decode_serde_as::<Hieues2>().expect("serde decode"),
        body
    );
    body.handbooks[0].reporting_records[1].push('+');
    assert!(encode(&body).is_err());
    assert!(to_body(&body).is_err());
}

/// Requires both decoders to reject a lexically valid segment.
fn reject(wire: &str) {
    assert!(decode(wire).is_err(), "legacy accepted {wire}");
    let segments = parse_message(wire.as_bytes()).expect("lexical fixture");
    assert!(
        segments[0].decode_serde_as::<Hieues2>().is_err(),
        "serde accepted {wire}"
    );
}

#[test]
fn never_guesses_a_boundary_or_coerces_invalid_fields() {
    let fixture = wire();
    for (from, to) in [
        ("FR:", "FR"),
        ("FR:", "FR::"),
        (":2009:", "+2009:"),
        ("5:2:3", "5:2"),
        ("999+3+4", "999+4+4"),
        ("999+3+4", "999+3+5"),
        ("+999+", "+99:9+"),
        ("+999+", "+@3@999+"),
        ("+3+4+", "+@1@3+4+"),
        ("+3+4+", "+3+@1@4+"),
        ("2006:", "006:"),
        ("12:12500,", "012:12500,"),
        ("12500,:", "12500,00:"),
        ("V;W", "V;;W"),
        ("GB;GBP;10000,", "GB;GBP"),
        ("GB;GBP;10000,", "GB;;10000,"),
        ("FR:", "@2@FR:"),
        ("V;W", "12345678901234567"),
        ("'", "+'"),
    ] {
        reject(&fixture.replacen(from, to, 1));
    }
    reject(&fixture.replace("5:2:3", "5:1:3"));
    assert!(matches!(
        decode(&fixture.replace("5:2:3", "5:1:3")),
        Err(DecodeError::WrongLayout { .. })
    ));
    for compact in ["2006:1:0,", "2006:1:0,::::FR:2009:0:0,", ""] {
        reject(&format!("HIEUES:5:2:3+1+1+1+{compact}'"));
    }
}

#[test]
fn invalid_typed_parameters_are_not_emitted() {
    let mut body = expected();
    body.handbooks[0].destinations.resize(100, None);
    assert!(encode(&body).is_err());
    assert!(to_body(&body).is_err());
    body.handbooks[0].destinations.clear();
    body.handbooks[0].instruction_keys.push("10;11".into());
    assert!(encode(&body).is_err());
    assert!(to_body(&body).is_err());
    body.handbooks.clear();
    assert!(encode(&body).is_err());
    assert!(to_body(&body).is_err());
}
