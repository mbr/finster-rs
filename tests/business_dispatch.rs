//! Exercises version selection at the typed business boundary.

use std::collections::BTreeSet;

use finster::{
    business::{Business, Error, supported_layouts, try_decode},
    parse_message,
};

/// Errors for a known layout must not fall through to a different codec.
#[test]
fn distinguishes_malformed_from_unsupported() {
    let segments = parse_message(b"HISALS:1:8:1+1+2+1'HISALS:2:9+1+2+1'HIXXX:3:8+@1@J'")
        .expect("valid framing");
    assert!(matches!(try_decode(&segments[0]), Err(Error::Invalid(_))));
    for seg in &segments[1..] {
        assert_eq!(try_decode(seg), Ok(None));
        assert_eq!(Business::decode(seg), Err(Error::Unsupported));
    }
}

/// The directory is unambiguous and each registration selects a codec.
#[test]
fn registered_layouts_are_unique_and_reachable() {
    let mut keys = BTreeSet::new();
    for (id, version) in supported_layouts() {
        assert!(keys.insert((id, version)), "duplicate: {id}:{version}");
        let wire = format!("{id}:1:{version}'");
        let seg = &parse_message(wire.as_bytes()).expect("valid header")[0];
        assert!(!matches!(
            try_decode(seg),
            Ok(None) | Err(Error::Unsupported)
        ));
    }
}

/// The common writer must select binary or escaped text framing per layout.
#[test]
fn typed_segments_preserve_mixed_framing() {
    let wire = b"HISAL:2:7:1+DE89370400440532013000:COBADEFFXXX+Konto?+Karte+EUR+C:0,:EUR:20241231'HIKAZ:3:7:1+@4@a'+?'";
    let mut result = Vec::new();
    for seg in parse_message(wire).expect("valid segments") {
        result.extend(
            Business::decode(&seg)
                .expect("registered layout")
                .encode(seg.seg_num(), seg.reference())
                .expect("representable segment"),
        );
    }
    assert_eq!(result, wire);
}
