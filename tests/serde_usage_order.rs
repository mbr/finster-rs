//! Checks date-bound TAN usage orders against literal bodies and the legacy codec.

use finster::{
    parse_message,
    security::pintan::Hktaz2,
    segments::Segment,
    serde::{de::from_body, ser::to_body},
    wire::writer::MessageWriter,
};
use jiff::civil::date;

/// Compares both codecs for every combination of optional date bounds.
#[test]
fn date_bound_positions() {
    let early = Some(date(12, 1, 2));
    let late = Some(date(2024, 2, 29));
    for (from, until, body) in [
        (None, None, b"".as_slice()),
        (early, None, b"+00120102"),
        (None, late, b"++20240229"),
        (early, late, b"+00120102+20240229"),
    ] {
        let order = Hktaz2 { from, until };
        let wire = [b"HKTAZ:7:2", body, b"'"].concat();
        let parsed = parse_message(&wire).expect("valid fixture");
        assert_eq!(
            parsed[0].decode_as::<Hktaz2>().expect("legacy order"),
            order
        );
        assert_eq!(from_body::<Hktaz2>(&parsed[0]).expect("Serde order"), order);
        assert_eq!(to_body(&order).expect("serde body"), body);
        let mut legacy = Vec::new();
        Segment::new(7, order)
            .write_to(&mut MessageWriter::new(&mut legacy))
            .expect("legacy segment");
        assert_eq!(wire, legacy);
    }
}

/// Rejects invalid calendar values, binary framing and excess positions.
#[test]
fn invalid_date_bounds() {
    for body in [
        "+20230229",
        "++2024121",
        "+2024010x",
        "+@8@20240101",
        "++@0@",
        "+20240101:",
        "+++",
    ] {
        let parsed = parse_message(format!("HKTAZ:7:2{body}'").as_bytes()).expect("valid framing");
        assert!(from_body::<Hktaz2>(&parsed[0]).is_err(), "accepted {body}");
        assert!(parsed[0].decode_as::<Hktaz2>().is_err());
    }
    let order = Hktaz2 {
        from: None,
        until: Some(date(-1, 1, 1)),
    };
    assert!(to_body(&order).is_err());
}
