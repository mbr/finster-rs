//! Offline Secoder fixtures, authored from the segment tables rather than a writer.

use finster::{
    field::security::secoder::{Profile, Signature},
    parse_message,
    segments::{Segment, hi::Hiazs1, hk::Hkazs1},
    wire::{ParsedSegment, writer::MessageWriter},
};
use sec::Secret;

/// Decodes a single schema fixture, requiring the wire layer to accept it first.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid wire syntax")
        .try_into()
        .expect("one segment");
    segment
}

/// Distinguishes visualization proof from order data and keeps secrets out of Debug.
#[test]
fn alternative_signature_layouts() {
    let wire = b"HKAZS:2:1+6+RAH:7+ref?+a++@4@\x00'?:+@3@+@\xff+++++n?+\xfc'";
    let o = parsed(wire)
        .decode_as::<Hkazs1>()
        .expect("visualized order");
    assert_eq!(o.profile, Profile::Rah(7));
    let Signature::Visualized {
        confirmation,
        order,
    } = &o.signature
    else {
        panic!("expected proof")
    };
    assert_eq!(confirmation.reveal(), b"\x00'?:");
    assert_eq!(order.reveal(), b"+@\xff");
    let debug = format!("{o:?}");
    assert!(!debug.contains("ref+a") && !debug.contains("43, 64, 255"));

    let wire = b"HKAZS:3:1+7+RDH:9+REF+++@1@?'";
    let decoded = parsed(wire).decode_as::<Hkazs1>().expect("native order");
    assert_eq!(decoded.profile, Profile::Rdh(9));
    assert!(matches!(decoded.signature, Signature::Native(order) if order.reveal() == b"?"));
}

/// Accepts all five inactive acknowledgement slots when explicitly empty.
#[test]
fn omitted_acknowledgement_tail() {
    let segment = parsed(b"HIAZS:4:1:3+7+++++'");
    segment.decode_as::<Hiazs1>().expect("empty tail");
}

/// Rejects syntactically valid wires with invalid versions, shapes or framing.
#[test]
fn rejects_malformed_signature_segments() {
    for wire in [
        b"HKAZS:3:2+7+RDH:9+REF+++@1@x'".as_slice(),
        b"HKAZS:3:1:1+7+RDH:9+REF+++@1@x'",
        b"HKAZS:3:1+8+RDH:9+REF+++@1@x'",
        b"HKAZS:3:1+7+RAH:8+REF+++@1@x'",
        b"HKAZS:3:1+7+RDH:4+REF+++@1@x'",
        b"HKAZS:3:1+6+RDH:9+REF+++@1@x'",
        b"HKAZS:3:1+7+RDH:9+REF++@1@x+@1@y'",
        b"HKAZS:3:1+7+RDH:9+REF+@0@++@1@x'",
        b"HKAZS:3:1+7+RDH:9+REF+++x'",
        b"HKAZS:3:1+7+RDH:9+REF+++@0@'",
        b"HKAZS:3:1+7+RDH:9+REF+++@1@x+INACTIVE'",
        b"HKAZS:3:1+7+RDH:9+REF+++@1@x+++++OK+EXTRA'",
    ] {
        assert!(parsed(wire).decode_as::<Hkazs1>().is_err(), "{wire:?}");
    }
    for wire in [
        b"HIACK:4:1:3+7'".as_slice(),
        b"HIAZS:4:2:3+7'",
        b"HIAZS:4:1+7'",
        b"HIAZS:4:1:3+6'",
        b"HIAZS:4:1:3+7++@1@x'",
        b"HIAZS:4:1:3+7+@0@'",
        b"HIAZS:4:1:3+7+:'",
        b"HIAZS:4:1:3+7++++++'",
    ] {
        assert!(parsed(wire).decode_as::<Hiazs1>().is_err(), "{wire:?}");
    }
}

/// Enforces the signature size cap on receive and before appending output.
#[test]
fn signature_size_boundaries() {
    for n in [4096, 4097] {
        let mut wire = format!("HKAZS:3:1+7+RDH:9+R+++@{n}@").into_bytes();
        wire.resize(wire.len() + n, b'x');
        wire.push(b'\'');
        let result = parsed(&wire).decode_as::<Hkazs1>();
        assert_eq!(result.is_ok(), n == 4096);
        let order = Hkazs1 {
            profile: Profile::Rdh(9),
            control_reference: Secret::new("R".into()),
            signature: Signature::Native(Secret::new(vec![b'x'; n])),
            continuation: None,
        };
        let mut out = vec![];
        let result = Segment::new(3, order).write_to(&mut MessageWriter::new(&mut out));
        if n == 4096 {
            result.expect("maximum permitted");
            assert_eq!(out, wire);
        } else {
            assert!(result.is_err());
            assert!(out.is_empty());
        }
    }
}
