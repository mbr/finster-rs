//! Formals D.4/D.5 response fixtures (including examples from chapter H).

use finster::{
    field::administration::profiles::{CompressionMethod, SecurityMethod, Supported},
    parse_message,
    segments::{
        SegmentPayload,
        hi::{Hikpv1, Hishv3},
    },
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Parses one original wire segment with framing information intact.
fn segment(wire: &str) -> ParsedSegment {
    parse_message(wire.as_bytes())
        .expect("wire syntax")
        .pop()
        .expect("segment")
}

/// Checks that a conflicting reference cannot append a segment.
fn reject_wrong_reference<T: SegmentPayload>(payload: &T) {
    let mut bytes = b"prefix".to_vec();
    assert!(matches!(
        MessageWriter::new(&mut bytes).write_payload(5, Some(8), payload),
        Err(WriteError::InvalidHeader)
    ));
    assert_eq!(bytes, b"prefix");
}

/// Checks when the published security offer may start advertising mixing.
#[test]
fn single_security_offer_cannot_be_mixed() {
    let mut offer = segment("HISHV:5:3:7+N+RDH:3'")
        .decode_as::<Hishv3>()
        .expect("security offer");
    assert_eq!(offer.methods[0].method, SecurityMethod::Rdh);
    assert_eq!(offer.methods[0].versions, [3]);
    reject_wrong_reference(&offer);

    offer.mixing_allowed = true;
    let mut bytes = b"prefix".to_vec();
    assert!(
        offer
            .encode(&mut MessageWriter::new(&mut bytes), 5)
            .is_err()
    );
    assert_eq!(bytes, b"prefix");

    offer.methods[0].versions.push(10);
    offer
        .encode(&mut MessageWriter::new(&mut bytes), 5)
        .expect("mixing distinct versions");
    assert_eq!(bytes, b"prefixHISHV:5:3:7+J+RDH:3:10'");
}

/// Checks the dictionary codes independently of the compression encoder.
#[test]
fn compression_dictionary() {
    let offer = segment("HIKPV:6:1:7+0:0+1:1+2:1+3:1+4:1+5:1+6:1+7:1+999:999'")
        .decode_as::<Hikpv1>()
        .expect("compression offers");
    reject_wrong_reference(&offer);
    assert_eq!(
        offer.methods.iter().map(|g| g.method).collect::<Vec<_>>(),
        [
            CompressionMethod::None,
            CompressionMethod::Lzw,
            CompressionMethod::Com,
            CompressionMethod::Lzss,
            CompressionMethod::LzHuf,
            CompressionMethod::Zip,
            CompressionMethod::Deflate,
            CompressionMethod::Bzip2,
            CompressionMethod::Agreed,
        ]
    );
}

/// Checks that NULL compression alone does not require deflate.
#[test]
fn null_only_offer() {
    let offer = Hikpv1 {
        reference: 7,
        methods: vec![Supported {
            method: CompressionMethod::None,
            versions: vec![0],
        }],
    };
    let mut bytes = Vec::new();
    offer
        .encode(&mut MessageWriter::new(&mut bytes), 6)
        .expect("NULL compression");
    assert_eq!(bytes, b"HIKPV:6:1:7+0:0'");
}

/// Rejects invalid mixing flags, version lists and compression combinations.
#[test]
fn rejects_invalid_wire_offers() {
    for wire in [
        "HISHV:5:3+N+RDH:3'",
        "HISHV:5:3:7+Y+RDH:3'",
        "HISHV:5:3:7+N:x+RDH:3'",
        "HISHV:5:3:7+@1@N+RDH:3'",
        "HISHV:5:3:7+J+RDH:3'",
        "HISHV:5:3:7+N+RSA:1'",
        "HISHV:5:3:7+N+RDH'",
        "HISHV:5:3:7+N+RDH:03'",
        "HISHV:5:3:7+N+RDH:11'",
        "HISHV:5:3:7+N+RDH:1:2:3:4:5:6:7:8:9:10'",
    ] {
        assert!(segment(wire).decode_as::<Hishv3>().is_err(), "{wire}");
    }
    for wire in [
        "HIKPV:6:1+0:0'",
        "HIKPV:6:1:7'",
        "HIKPV:6:1:7+0:1'",
        "HIKPV:6:1:7+1:1'",
        "HIKPV:6:1:7+6:1+8:1'",
        "HIKPV:6:1:7+6:1000'",
        "HIKPV:6:1:7+6:@1@1'",
        "HIKPV:6:1:7+0:0+0:0+0:0+0:0+0:0+0:0+0:0+0:0+0:0+0:0'",
    ] {
        assert!(segment(wire).decode_as::<Hikpv1>().is_err(), "{wire}");
    }
}
