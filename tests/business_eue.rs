//! Independent wire fixtures for euro express transfer parameters.

use finster::{
    business::{self, eue::Hieues2},
    parse_message,
    segments::DecodeError,
    wire::writer::WriteError,
};

/// Parses the fixture without discarding binary framing.
fn decode(wire: &str) -> Result<Hieues2, DecodeError> {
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

/// Serializes a payload under its registered header with a customer reference.
fn encode(payload: &Hieues2) -> Result<Vec<u8>, WriteError> {
    business::encode(payload, 5, Some(3))
}

#[test]
fn repeated_handbooks_have_exact_boundaries() {
    let fixture = wire();
    let body = decode(&fixture).expect("valid fixture");
    let [first, second] = body.handbooks.as_slice() else {
        panic!("expected two editions");
    };
    assert_eq!((first.year, second.year), (2006, 2009));
    let [Some(gb), None, Some(fr)] = first.destinations.as_slice() else {
        panic!("expected destinations in slots one and three");
    };
    assert_eq!((gb.country.as_str(), fr.country.as_str()), ("GB", "FR"));
    assert!(gb.limit.is_some() && fr.limit.is_none());
    assert!(second.destinations.is_empty());
}

/// Counts unescaped Latin-1 characters, not UTF-8 bytes or wire escapes.
#[test]
fn handbook_list_at_latin1_width_limit() {
    let mut body = decode(&wire()).expect("valid fixture");
    body.handbooks[0].reporting_records = vec!["\u{e4}".repeat(14), "+".into()];
    let fixture = wire();
    let (prefix, suffix) = fixture.split_once("V;W").expect("reporting records");
    let latin1 = [prefix.as_bytes(), &[0xe4; 14], b";?+", suffix.as_bytes()].concat();
    assert_eq!(encode(&body).expect("sixteen Latin-1 characters"), latin1);
    let decoded: Hieues2 = parse_message(&latin1).expect("wire syntax")[0]
        .decode_as()
        .expect("sixteen Latin-1 characters");
    assert_eq!(
        decoded.handbooks[0].reporting_records,
        body.handbooks[0].reporting_records
    );
    body.handbooks[0].reporting_records[1].push('+');
    assert!(encode(&body).is_err());
}

/// Requires the handbook layout to reject a lexically valid fixture.
fn reject(wire: &str) {
    assert!(
        matches!(decode(wire), Err(DecodeError::Payload(_))),
        "accepted or misclassified {wire}"
    );
}

#[test]
fn never_guesses_a_boundary_or_coerces_invalid_fields() {
    let fixture = wire();
    for (from, to) in [
        ("FR:", "FR"),
        ("FR:", "FR::"),
        (":2009:", "+2009:"),
        ("2006:", "006:"),
        ("12:12500,", "012:12500,"),
        ("V;W", "V;;W"),
        ("GB;GBP;10000,", "GB;GBP"),
        ("GB;GBP;10000,", "GB;;10000,"),
        ("FR:", "@2@FR:"),
        ("V;W", "12345678901234567"),
        ("'", "+'"),
    ] {
        reject(&fixture.replacen(from, to, 1));
    }
    for compact in ["2006:1:0,", "2006:1:0,::::FR:2009:0:0,", ""] {
        reject(&format!("HIEUES:5:2:3+1+1+1+{compact}'"));
    }
}

#[test]
fn invalid_typed_parameters_are_not_emitted() {
    let mut body = decode(&wire()).expect("valid fixture");
    body.handbooks[0].destinations.resize(100, None);
    assert!(encode(&body).is_err());
    body.handbooks[0].destinations.clear();
    body.handbooks[0].instruction_keys.push("10;11".into());
    assert!(encode(&body).is_err());
    body.handbooks.clear();
    assert!(encode(&body).is_err());
}
