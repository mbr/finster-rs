//! Independent wire examples for the mailbox conversation parameter layout.

use finster::{
    business::{
        Error, encode,
        pks::{Choice, Hipkss1},
    },
    field::job::{JobParameters, SecurityClass},
    parse_message,
    segments::DecodeError,
    serde::ser::to_body,
};
use serde::{Deserialize, de::value::StrDeserializer};

/// Parses one syntactically valid segment before applying its layout.
fn decode(wire: &[u8]) -> Result<Hipkss1, DecodeError<Error>> {
    let segment = &parse_message(wire).expect("valid FinTS framing")[0];
    let legacy = segment.decode_as::<Hipkss1>();
    let derived = segment.decode_serde_as::<Hipkss1>();
    assert_eq!(legacy.as_ref().ok(), derived.as_ref().ok());
    if let Ok(value) = derived {
        let start = wire.iter().position(|b| *b == b'+').expect("body");
        assert_eq!(
            to_body(&value).expect("encode body"),
            wire[start..wire.len() - 1]
        );
    }
    legacy
}

/// Constructs a typed choice independently of the parser.
fn choice(index: u8, label: &str) -> Choice {
    Choice {
        index,
        label: label.to_owned(),
    }
}

/// Distinguishes flag-like labels from flags and counts unescaped Latin-1.
#[test]
fn bare_flag_separates_mandatory_lists() {
    let wire = b"HIPKSS:9:1:3+999+3+4+J:N:2;N:99;R\xfcckruf?+Brief:J:3;J:1;Giro?:Konto'";
    let expected = Hipkss1 {
        job: JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation)
            .expect("valid limits"),
        permits_contact_method: true,
        structured_text: false,
        contact_methods: vec![choice(2, "N"), choice(99, "R\u{fc}ckruf+Brief")],
        permits_subject_area: true,
        subject_areas: vec![choice(3, "J"), choice(1, "Giro:Konto")],
    };
    assert_eq!(decode(wire).expect("valid choices"), expected);
    assert_eq!(
        encode(&expected, 9, Some(3)).expect("valid parameters"),
        wire
    );
}

/// A standalone choice occupies one scalar, not a nested pair.
#[test]
fn standalone_choice_uses_first_semicolon() {
    let wire = b"HIPKSS:9:1:3+1+0+0+N:N:9;A?+B;C:N:1;Y'";
    let body = decode(wire).expect("valid choices");
    let scalar = StrDeserializer::<finster::serde::Error>::new("9;A+B;C");
    assert_eq!(
        Choice::deserialize(scalar).expect("choice"),
        body.contact_methods[0]
    );
    assert_eq!(body.contact_methods, [choice(9, "A+B;C")]);
    assert_eq!(encode(&body, 9, Some(3)).expect("legacy choices"), wire);
    assert_eq!(
        to_body(&body.contact_methods[0]).expect("valid choice"),
        b"+9;A?+B;C"
    );
}

/// Rejects empty choices, spurious boundaries, binary DEs and invalid labels.
#[test]
fn malformed_parameters_are_not_guessed() {
    for params in [
        "J:N:J:1;X",
        "J:N:1;X:N",
        "J:N:1;X:1;Y",
        "J:N:1;X::J:2;Y",
        "J:N:1;X:J:N:1;Y",
        "J:N:X:J:1;Y",
        "J:N:1;X:N:Y",
        "J:N:0;X:N:1;Y",
        "J:N:01;X:N:1;Y",
        "J:N:100;X:N:1;Y",
        "J:N:1;:J:2;Y",
        "J:N:1;X:J:2;123456789012345678901",
        "J:N:1;X:J:1; Y",
        "J:N:@3@1;X:J:1;Y",
        "J:N:1;X:@1@J:2;Y",
        "1:N:1;X:J:2;Y",
        "J:N:1;X:J:2;Y+",
    ] {
        let wire = format!("HIPKSS:9:1:3+1+0+0+{params}'");
        assert!(decode(wire.as_bytes()).is_err(), "{params}");
    }
    for prefix in [
        "HIPKSS:9:1+1+0+0",
        "HIPKSS:9:2:3+1+0+0",
        "HIPKSS:9:1:3+01+0+0",
        "HIPKSS:9:1:3+1000+0+0",
        "HIPKSS:9:1:3+1:+0+0",
        "HIPKSS:9:1:3+1+4+0",
        "HIPKSS:9:1:3+1+0+5",
    ] {
        assert!(
            decode(format!("{prefix}+N:J:1;X:N:1;Y'").as_bytes()).is_err(),
            "{prefix}"
        );
    }
}

/// Verifies both list limits, including layouts with permission flags cleared.
#[test]
fn repeated_choice_bounds_apply_independently() {
    let choices = (1..=99)
        .map(|i| format!("{i};X"))
        .collect::<Vec<_>>()
        .join(":");
    let prefix = "HIPKSS:1:1:1+0+0+0+N:J";
    let wire = format!("{prefix}:{choices}:N:{choices}'");
    let mut body = decode(wire.as_bytes()).expect("maximum counts");
    assert_eq!(
        encode(&body, 1, Some(1)).expect("valid lists"),
        wire.as_bytes()
    );
    for (a, b) in [
        (format!("{choices}:1;Y"), "1;Y".into()),
        ("1;Y".into(), format!("{choices}:1;Y")),
    ] {
        assert!(decode(format!("{prefix}:{a}:N:{b}'").as_bytes()).is_err());
    }
    assert!(encode(&body, 1, None).is_err());
    body.contact_methods[0].label = "\u{20ac}".into();
    assert!(encode(&body, 1, Some(1)).is_err());
    assert!(to_body(&body).is_err());
    body.contact_methods.clear();
    assert!(to_body(&body).is_err());
    assert!(encode(&body, 1, Some(1)).is_err());
}
