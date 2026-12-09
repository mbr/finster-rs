//! Checks date-bound TAN usage orders against literal wire fixtures.

use finster::{
    parse_message, security::pintan::Hktaz2, segments::DecodeError, wire::writer::MessageWriter,
};
use jiff::civil::date;

/// Checks the position of each optional date bound.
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
        assert_eq!(parsed[0].decode_as::<Hktaz2>().expect("valid order"), order);
        let mut out = Vec::new();
        MessageWriter::new(&mut out)
            .write_payload(7, None, &order)
            .expect("encode date bounds");
        assert_eq!(out, wire);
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
        assert!(
            matches!(
                parsed[0].decode_as::<Hktaz2>(),
                Err(DecodeError::Payload(_))
            ),
            "accepted {body}"
        );
    }
    let order = Hktaz2 {
        from: None,
        until: Some(date(-1, 1, 1)),
    };
    let mut out = Vec::new();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(7, None, &order)
            .is_err()
    );
    assert!(out.is_empty());
}
