//! Independent wire fixtures for euro express transfer parameters.

use finster::{
    business::{
        Error,
        eue::{Body, Destination, Handbook, LAYOUTS},
    },
    field::{
        Amount,
        job::{JobParameters, SecurityClass},
    },
    parse_message,
};

/// Parses the fixture without discarding binary framing.
fn decode(wire: &str) -> Result<Body, Error> {
    let segments = parse_message(wire.as_bytes()).expect("lexical fixture");
    Body::decode(&segments[0])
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
fn expected() -> Body {
    Body {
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

#[test]
fn repeated_handbooks_have_exact_boundaries() {
    assert_eq!(LAYOUTS, &[("HIEUES", 2)]);
    assert_eq!(decode(&wire()), Ok(expected()));
    assert_eq!(
        expected().encode(5, Some(3)).expect("serialize parameters"),
        wire().as_bytes()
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
        assert!(
            decode(&fixture.replacen(from, to, 1)).is_err(),
            "accepted {from} -> {to}"
        );
    }
    assert_eq!(
        decode(&fixture.replace("5:2:3", "5:1:3")),
        Err(Error::Unsupported)
    );
    for compact in ["2006:1:0,", "2006:1:0,::::FR:2009:0:0,", ""] {
        assert!(decode(&format!("HIEUES:5:2:3+1+1+1+{compact}'")).is_err());
    }
}

#[test]
fn invalid_typed_parameters_are_not_emitted() {
    let mut body = expected();
    assert!(body.encode(5, None).is_err());
    body.handbooks[0].destinations.resize(100, None);
    assert!(body.encode(5, Some(3)).is_err());
    body.handbooks[0].destinations.clear();
    body.handbooks[0].instruction_keys.push("10;11".into());
    assert!(body.encode(5, Some(3)).is_err());
    body.handbooks.clear();
    assert!(body.encode(5, Some(3)).is_err());
}
