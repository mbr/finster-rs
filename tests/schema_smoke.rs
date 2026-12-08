//! Round-trips synthetic structural examples for the entire generated registry.

use std::collections::BTreeSet;

use finster::{
    parse_message,
    schema::{Body, layouts::LAYOUTS},
};

/// Checks that every exact registration preserves canonical field positions.
#[test]
fn round_trip_registered_layouts() {
    let mut seen = BTreeSet::new();
    for (i, wire) in include_str!("../tools/schema/smoke.txt")
        .lines()
        .enumerate()
    {
        if wire.starts_with('#') {
            continue;
        }
        let line = i + 1;
        let message = parse_message(wire.as_bytes()).unwrap_or_else(|e| panic!("line {line}: {e}"));
        let [segment] = message.as_slice() else {
            panic!("line {line}: expected one segment")
        };
        let code = segment.seg_type();
        let version = segment.version();
        let body = Body::decode(segment)
            .unwrap_or_else(|e| panic!("line {line}, {code} v{version}: {e}"))
            .expect("fixture must select a registered layout");
        let encoded = body
            .encode(segment.seg_num(), segment.reference())
            .unwrap_or_else(|e| panic!("line {line}, {code} v{version}: {e}"));
        assert_eq!(encoded, wire.as_bytes(), "line {line}, {code} v{version}");
        let reparsed = parse_message(&encoded).expect("valid generated wire");
        Body::decode(&reparsed[0])
            .expect("valid generated body")
            .expect("registered layout");
        seen.insert((code.to_owned(), version));
    }
    let expected: BTreeSet<_> = LAYOUTS
        .iter()
        .map(|&(code, v)| (code.to_owned(), v))
        .collect();
    assert!(
        seen == expected,
        "missing: {:?}; unregistered: {:?}",
        expected.difference(&seen),
        seen.difference(&expected),
    );
}
