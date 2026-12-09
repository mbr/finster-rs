//! Verification orders and bank responses (FinTS 3.0 VOP C.10.7).

#[path = "extensions/fixture.rs"]
mod fixture;
#[path = "extensions/parameters.rs"]
mod parameters;
#[path = "extensions/result.rs"]
mod result;

use finster::{
    segments::{
        hi::Hivoo1,
        hk::{Hkvpa1, Hkvpp1},
    },
    wire::writer::MessageWriter,
};
use fixture::parsed;

/// The descriptors share a group; polling ID and continuation are separate
/// groups even when the intervening page size is omitted.
#[test]
fn polling_request_matches_wire_fixture() {
    let request = Hkvpp1 {
        report_descriptors: vec!["urn:example:a".into(), "urn:example:b".into()],
        polling_id: Some(vec![0xff, b'+', b'\'']),
        max_entries: None,
        continuation: Some("n+2".into()),
    };
    let mut wire = Vec::new();
    MessageWriter::new(&mut wire)
        .write_payload(4, None, &request)
        .expect("valid poll");
    assert_eq!(
        wire,
        b"HKVPP:4:1+urn?:example?:a:urn?:example?:b+@3@\xff+'++n?+2'"
    );
}

/// Report descriptors are required text entries; polling with an ID also
/// needs a continuation point, and the optional page limit is 1..=9999.
#[test]
fn verification_request_constraints() {
    parsed(b"HKVPP:4:1+r++9999+point'")
        .decode_as::<Hkvpp1>()
        .expect("a continuation does not require a polling ID");
    for wire in [
        b"HKVPP:4:1'".as_slice(),
        b"HKVPP:4:1+r::s'",
        b"HKVPP:4:1+ padded'",
        b"HKVPP:4:1+@1@r'",
        b"HKVPP:4:1+r+@2@id'",
        b"HKVPP:4:1+r++0'",
        b"HKVPP:4:1+r++10000'",
    ] {
        assert!(
            parsed(wire).decode_as::<Hkvpp1>().is_err(),
            "accepted {wire:?}"
        );
    }
    for descriptors in [vec!["R".into(); 100], vec!["R".repeat(257)]] {
        let request = Hkvpp1 {
            report_descriptors: descriptors,
            polling_id: None,
            max_entries: None,
            continuation: None,
        };
        assert!(
            MessageWriter::new(&mut Vec::new())
                .write_payload(4, None, &request)
                .is_err()
        );
    }
}

/// Empty confirmation IDs and disclosures beyond the opt-out limit cannot be used.
#[test]
fn confirmation_and_opt_out_enforce_field_limits() {
    assert!(parsed(b"HKVPA:4:1+@0@'").decode_as::<Hkvpa1>().is_err());
    let response = Hivoo1 {
        vop_id: vec![0],
        disclosure: Some("x".repeat(65536)),
    };
    assert!(
        MessageWriter::new(&mut Vec::new())
            .write_payload(4, Some(3), &response)
            .is_err()
    );
}
