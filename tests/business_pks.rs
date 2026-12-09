//! Independent wire examples for the mailbox conversation parameter layout.

use finster::{
    field::{
        business::{encode, pks::Choice},
        job::{JobParameters, SecurityClass},
    },
    parse_message,
    segments::{DecodeError, hi::Hipkss1},
};

/// Parses one syntactically valid segment before applying its layout.
fn decode(wire: &[u8]) -> Result<Hipkss1, DecodeError> {
    parse_message(wire).expect("valid FinTS framing")[0].decode_as()
}

/// Constructs a typed choice independently of the parser.
fn choice(index: u8, label: &str) -> Choice {
    Choice {
        index,
        label: label.to_owned(),
    }
}

/// Distinguishes flag-like labels from the flag separating the lists.
#[test]
fn bare_flag_separates_mandatory_lists() {
    let wire = b"HIPKSS:9:1:3+999+3+4+J:N:2;N:99;R\xfcckruf?+Brief:J:3;J:1;B;C'";
    let expected = Hipkss1 {
        job: JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation)
            .expect("valid limits"),
        permits_contact_method: true,
        structured_text: false,
        contact_methods: vec![choice(2, "N"), choice(99, "R\u{fc}ckruf+Brief")],
        permits_subject_area: true,
        subject_areas: vec![choice(3, "J"), choice(1, "B;C")],
    };
    assert_eq!(decode(wire).expect("valid choices"), expected);
    assert_eq!(
        encode(&expected, 9, Some(3)).expect("valid parameters"),
        wire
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
        "J:N:0;X:N:1;Y",
        "J:N:01;X:N:1;Y",
        "J:N:100;X:N:1;Y",
        "J:N:1;:J:2;Y",
        "J:N:1;X:J:2;123456789012345678901",
        "J:N:1;X:J:1; Y",
        "J:N:@3@1;X:J:1;Y",
        "J:N:1;X:@1@J:2;Y",
        "1:N:1;X:J:2;Y",
    ] {
        let wire = format!("HIPKSS:9:1:3+1+0+0+{params}'");
        assert!(decode(wire.as_bytes()).is_err(), "{params}");
    }
    assert!(decode(b"HIPKSS:9:1:3+1+4+0+N:J:1;X:N:1;Y'").is_err());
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
    for (a, b) in [
        (format!("{choices}:1;Y"), "1;Y".into()),
        ("1;Y".into(), format!("{choices}:1;Y")),
    ] {
        assert!(decode(format!("{prefix}:{a}:N:{b}'").as_bytes()).is_err());
    }
    body.contact_methods[0].index = 0;
    assert!(encode(&body, 1, Some(1)).is_err());
    body.contact_methods.clear();
    assert!(encode(&body, 1, Some(1)).is_err());
}
