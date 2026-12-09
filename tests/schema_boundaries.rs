//! Checks wire boundaries shared across generated records.

use finster::{
    parse_message,
    schema::{Body, Error},
};

/// Requires exactly one lexically valid segment before testing the schema.
fn decode(wire: &[u8]) -> Result<Option<Body>, Error> {
    let segments = parse_message(wire).expect("valid wire framing");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment");
    };
    Body::decode(segment)
}

/// Rejects unrepresentable local times, and the unused reference in HISZT.
#[test]
fn validates_server_time_without_changing_seconds() {
    let body = decode(b"HISZT:3:1+20250131:125959+MEZ'")
        .expect("valid server time")
        .expect("registered");
    assert!(body.encode(3, Some(1)).is_err());
    assert!(decode(b"HISZT:3:1+20250131:125960+MEZ'").is_err());
    assert!(decode(b"HISZT:3:1:1+20250131:125959+MEZ'").is_err());
}

/// Rejects invalid scalar spellings in otherwise valid nested transfer groups.
#[test]
fn rejects_malformed_transfer_fields() {
    for (account, amount) in [
        ("::::02X:", "0,01:EUR"),
        ("::::028:", "0,010:EUR"),
        ("::::028:", "0.01:EUR"),
        ("::::028:", "0,01:Eur"),
        ("::::028:", "0,01:EU"),
        (" leading-space", "0,01:EUR"),
        ("01234567890123456789012345678901234", "0,01:EUR"),
        (":012345678901", "0,01:EUR"),
    ] {
        let wire = format!("HKIPE:1:1+{account}+{amount}+descriptor+@0@'");
        assert!(decode(wire.as_bytes()).is_err(), "{wire}");
    }
}

/// Accepts an explicitly padded tail, but counts empty slots against the limit.
#[test]
fn accepts_bounded_trailing_omissions() {
    let body = decode(b"HKFRD:3:2+++2001++++++++'")
        .expect("nine year slots")
        .expect("registered");
    assert_eq!(
        body.encode(3, None).expect("emit canonical tail"),
        b"HKFRD:3:2+++2001'"
    );
    assert!(decode(b"HKFRD:3:2+++2001+++++++++'").is_err());
    let sparse = decode(b"HKFRD:3:2+++2001++2003'")
        .expect("interior omitted year")
        .expect("registered");
    assert_eq!(
        sparse.encode(3, None).expect("compact repeated years"),
        b"HKFRD:3:2+++2001+2003'"
    );
}

/// Never guesses the version of an unresolved group or uses an index as a layout.
#[test]
fn ambiguous_source_layouts_stay_unregistered() {
    for key in [
        "HIAUPS:1:1",
        "HIPOF:1:2",
        "HIUTA:1:1",
        "HIUTA:1:2",
        "HIWSO:1:4",
        "HIWSO:1:5",
        "HKPOF:1:2",
        "HKWOA:1:4",
        "HICANS:1:1",
    ] {
        assert!(matches!(decode(format!("{key}'").as_bytes()), Ok(None)));
    }
}
