//! Checks wire boundaries shared across generated records.

mod schema_support;

use finster::schema::layouts::{Hiszt1, Hkfrd2, Hkipe1};
use schema_support::{decode, encoded};

/// Rejects unrepresentable local times, and the unused reference in HISZT.
#[test]
fn validates_server_time_without_changing_seconds() {
    let body = decode::<Hiszt1>(b"HISZT:3:1+20250131:125959+MEZ'").expect("valid server time");
    assert!(encoded(&body, 3, Some(1)).is_err());
    assert!(decode::<Hiszt1>(b"HISZT:3:1+20250131:125960+MEZ'").is_err());
    assert!(decode::<Hiszt1>(b"HISZT:3:1:1+20250131:125959+MEZ'").is_err());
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
        assert!(decode::<Hkipe1>(wire.as_bytes()).is_err(), "{wire}");
    }
    assert!(decode::<Hkipe1>(b"HKIPE:1:1+::::028:++descriptor+text'").is_err());
}

/// Accepts an explicitly padded tail, but counts empty slots against the limit.
#[test]
fn accepts_bounded_trailing_omissions() {
    let body = decode::<Hkfrd2>(b"HKFRD:3:2+++2001++++++++'").expect("nine year slots");
    assert_eq!(
        encoded(&body, 3, None).expect("emit canonical tail"),
        b"HKFRD:3:2+++2001'"
    );
    assert!(decode::<Hkfrd2>(b"HKFRD:3:2+++2001+++++++++'").is_err());
    let sparse = decode::<Hkfrd2>(b"HKFRD:3:2+++2001++2003'").expect("interior omitted year");
    assert_eq!(
        encoded(&sparse, 3, None).expect("compact repeated years"),
        b"HKFRD:3:2+++2001+2003'"
    );
}
