//! Offline Secoder fixtures, authored from the segment tables rather than a writer.

use finster::{
    parse_message,
    security::secoder::{Hiazs1, Hkazs1, Profile, Signature},
    segments::{Segment, SegmentPayload},
    serde::ser::to_body,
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

/// Checks encoded bytes against an independently supplied literal.
fn check_write<T: SegmentPayload>(value: &T, seq: u16, reference: Option<u16>, expected: &[u8]) {
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(seq, reference, value)
        .expect("valid fields");
    assert_eq!(out, expected);
    let body_start = expected.iter().position(|&b| b == b'+').expect("body");
    assert_eq!(
        to_body(value).expect("serialize body"),
        expected[body_start..expected.len() - 1]
    );
}

/// Checks both process layouts, omitted fields, opaque bytes and Latin-1 text.
#[test]
fn alternative_signature_layouts() {
    let wire = b"HKAZS:2:1+6+RAH:7+ref?+a++@4@\x00'?:+@3@+@\xff+++++n?+\xfc'";
    let o = parsed(wire)
        .decode_as::<Hkazs1>()
        .expect("visualized order");
    assert_eq!(o.profile, Profile::Rah(7));
    assert_eq!(o.control_reference.reveal(), "ref+a");
    assert_eq!(
        o.continuation.as_ref().expect("continuation").reveal(),
        "n+\u{fc}"
    );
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
    check_write(&o, 2, None, wire);

    let wire = b"HKAZS:3:1+7+RDH:9+REF+++@1@?'";
    let native = Hkazs1 {
        profile: Profile::Rdh(9),
        control_reference: Secret::new("REF".into()),
        signature: Signature::Native(Secret::new(vec![b'?'])),
        continuation: None,
    };
    check_write(&native, 3, None, wire);
    let decoded = parsed(wire).decode_as::<Hkazs1>().expect("native order");
    assert_eq!(decoded.profile, native.profile);
    assert_eq!(
        decoded.control_reference.reveal(),
        native.control_reference.reveal()
    );
    assert!(decoded.continuation.is_none());
    assert!(matches!(decoded.signature, Signature::Native(order) if order.reveal() == b"?"));
    let wire = b"HIAZS:4:1:3+7'";
    assert_eq!(
        parsed(wire).decode_as::<Hiazs1>().expect("acknowledgement"),
        Hiazs1
    );
    check_write(&Hiazs1, 4, Some(3), wire);
}

/// Accepts explicitly empty optional tails while writing their canonical form.
#[test]
fn omitted_acknowledgement_tail() {
    let segment = parsed(b"HIAZS:4:1:3+7+++++'");
    let ack = segment.decode_as::<Hiazs1>().expect("empty tail");
    check_write(&ack, 4, Some(3), b"HIAZS:4:1:3+7'");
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
        b"HKAZS:3:1+7+RDH:09+REF+++@1@x'",
        b"HKAZS:3:1+7+RDH:9+@3@REF+++@1@x'",
        b"HKAZS:3:1+7+RDH:9+REF:X+++@1@x'",
        b"HKAZS:3:1+6+RDH:9+REF+++@1@x'",
        b"HKAZS:3:1+7+RDH:9+REF++@1@x+@1@y'",
        b"HKAZS:3:1+7+RDH:9+REF+@0@++@1@x'",
        b"HKAZS:3:1+7+RDH:9+REF+++x'",
        b"HKAZS:3:1+7+RDH:9+REF+++@0@'",
        b"HKAZS:3:1+7+RDH:9+REF+++@1@x+INACTIVE'",
        b"HKAZS:3:1+7+RDH:9+REF+++@1@x+++++OK+EXTRA'",
        b"HIACK:4:1:3+7'",
        b"HIAZS:4:2:3+7'",
        b"HIAZS:4:1+7'",
        b"HIAZS:4:1:3+6'",
        b"HIAZS:4:1:3+7++@1@x'",
        b"HIAZS:4:1:3+7+@0@'",
        b"HIAZS:4:1:3+7+:'",
        b"HIAZS:4:1:3+7++++++'",
    ] {
        let s = parsed(wire);
        assert!(
            s.decode_as::<Hkazs1>().is_err() && s.decode_as::<Hiazs1>().is_err(),
            "accepted malformed test fixture: {wire:?}"
        );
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
        assert_eq!(to_body(&order).is_ok(), n == 4096);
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
