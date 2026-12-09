//! Formals D.4/D.5 response fixtures (including examples from chapter H).

use finster::{
    administration::profiles::{CompressionMethod, Hikpv1, Hishv3, SecurityMethod, Supported},
    parse_message,
    segments::SegmentPayload,
    serde::ser::to_body,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Parses one original wire segment with framing information intact.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("wire syntax")
        .pop()
        .expect("segment")
}

/// Extracts the unmodified body bytes from a complete legacy encoding.
fn legacy_body(bytes: &[u8]) -> &[u8] {
    let body_start = bytes.iter().position(|&b| b == b'+').expect("body");
    bytes[body_start..].strip_suffix(b"'").expect("terminator")
}

/// Checks that only the profile's own reference can be written.
fn check_writer<T: SegmentPayload + serde::Serialize>(
    number: u16,
    reference: u16,
    payload: &T,
    wire: &[u8],
) {
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    writer
        .write_payload(number, Some(reference), payload)
        .expect("matching reference");
    assert!(matches!(
        writer.write_payload(number, Some(reference + 1), payload),
        Err(WriteError::InvalidHeader)
    ));
    assert_eq!(bytes, wire);
}

/// Constructs an expected group independently of the wire codec.
fn group<M>(method: M, versions: &[u16]) -> Supported<M> {
    Supported {
        method,
        versions: versions.to_vec(),
    }
}

/// Checks the published example and repeated profile and version fields.
#[test]
fn security_offers_match_wire_and_model() {
    for (wire, expected) in [
        (
            b"HISHV:5:3:7+N+RDH:3'".as_slice(),
            Hishv3 {
                reference: 7,
                mixing_allowed: false,
                methods: vec![group(SecurityMethod::Rdh, &[3])],
            },
        ),
        (
            b"HISHV:5:3:4+J+DDV:1+RAH:7:9:10+PIN:2'",
            Hishv3 {
                reference: 4,
                mixing_allowed: true,
                methods: vec![
                    group(SecurityMethod::Ddv, &[1]),
                    group(SecurityMethod::Rah, &[7, 9, 10]),
                    group(SecurityMethod::Pin, &[2]),
                ],
            },
        ),
    ] {
        assert_eq!(
            segment(wire)
                .decode_as::<Hishv3>()
                .expect("security offers"),
            expected
        );
        let mut bytes = Vec::new();
        expected
            .encode(&mut MessageWriter::new(&mut bytes), 5)
            .expect("valid security response");
        assert_eq!(bytes, wire);
        check_writer(5, expected.reference, &expected, wire);
        assert_eq!(
            to_body(&expected).expect("serde security"),
            legacy_body(&bytes)
        );
        assert_eq!(
            segment(&bytes)
                .decode_serde_as::<Hishv3>()
                .expect("serde decode"),
            expected
        );
    }
}

/// Checks NULL compression, the deflate requirement and the negotiated code.
#[test]
fn compression_offers_match_wire_and_model() {
    for (wire, methods) in [
        (
            b"HIKPV:6:1:7+0:0'".as_slice(),
            vec![group(CompressionMethod::None, &[0])],
        ),
        (
            b"HIKPV:6:1:7+0:0+1:1+2:1+3:1+4:1+5:1+6:1+7:1+999:999'",
            vec![
                group(CompressionMethod::None, &[0]),
                group(CompressionMethod::Lzw, &[1]),
                group(CompressionMethod::Com, &[1]),
                group(CompressionMethod::Lzss, &[1]),
                group(CompressionMethod::LzHuf, &[1]),
                group(CompressionMethod::Zip, &[1]),
                group(CompressionMethod::Deflate, &[1]),
                group(CompressionMethod::Bzip2, &[1]),
                group(CompressionMethod::Agreed, &[999]),
            ],
        ),
        (
            b"HIKPV:6:1:7+6:1+999:1:42'",
            vec![
                group(CompressionMethod::Deflate, &[1]),
                group(CompressionMethod::Agreed, &[1, 42]),
            ],
        ),
    ] {
        let expected = Hikpv1 {
            reference: 7,
            methods,
        };
        assert_eq!(
            segment(wire)
                .decode_as::<Hikpv1>()
                .expect("compression offers"),
            expected
        );
        let mut bytes = Vec::new();
        expected
            .encode(&mut MessageWriter::new(&mut bytes), 6)
            .expect("valid compression response");
        assert_eq!(bytes, wire);
        check_writer(6, expected.reference, &expected, wire);
        assert_eq!(
            to_body(&expected).expect("serde compression"),
            legacy_body(&bytes)
        );
        assert_eq!(
            segment(&bytes)
                .decode_serde_as::<Hikpv1>()
                .expect("serde decode"),
            expected
        );
    }
}

/// Rejects unsupported headers, malformed groups and disguised binary fields.
#[test]
fn rejects_invalid_wire_offers() {
    for wire in [
        "HISHV:5:2:7+N+RDH:3'",
        "HISPAS:5:3:7+N+RDH:3'",
        "HISHV:5:3+N+RDH:3'",
        "HISHV:5:3:7+N'",
        "HISHV:5:3:7+Y+RDH:3'",
        "HISHV:5:3:7+N:x+RDH:3'",
        "HISHV:5:3:7+J+RDH:3'",
        "HISHV:5:3:7+N+RSA:1'",
        "HISHV:5:3:7+N+RDH'",
        "HISHV:5:3:7+N+RDH:03'",
        "HISHV:5:3:7+N+RDH:11'",
        "HISHV:5:3:7+N+RDH:1:2:3:4:5:6:7:8:9:10'",
        "HISHV:5:3:7+@1@N+RDH:3'",
        "HISHV:5:3:7+N+@3@RDH:3'",
        "HISHV:5:3:7+N+RDH:@1@3'",
    ] {
        assert!(
            segment(wire.as_bytes()).decode_as::<Hishv3>().is_err()
                && segment(wire.as_bytes())
                    .decode_serde_as::<Hishv3>()
                    .is_err(),
            "{wire}"
        );
    }
    for wire in [
        "HIKPV:6:2:7+0:0'",
        "HIKPV:6:1+0:0'",
        "HIKPV:6:1:7+@1@0:0'",
        "HIKPV:6:1:7+6:1:'",
        "HIKPV:6:1:7'",
        "HIKPV:6:1:7+0:1'",
        "HIKPV:6:1:7+1:1'",
        "HIKPV:6:1:7+6:1+8:1'",
        "HIKPV:6:1:7+6:1+007:1'",
        "HIKPV:6:1:7+6:1000'",
        "HIKPV:6:1:7+6:@1@1'",
        "HIKPV:6:1:7+0:0+0:0+0:0+0:0+0:0+0:0+0:0+0:0+0:0+0:0'",
    ] {
        assert!(
            segment(wire.as_bytes()).decode_as::<Hikpv1>().is_err()
                && segment(wire.as_bytes())
                    .decode_serde_as::<Hikpv1>()
                    .is_err(),
            "{wire}"
        );
    }
}

/// Verifies failed model validation cannot append even a partial header.
#[test]
fn invalid_models_leave_writer_unchanged() {
    let mut bytes = b"prefix".to_vec();
    let mut out = MessageWriter::new(&mut bytes);
    let security = Hishv3 {
        reference: 4,
        mixing_allowed: false,
        methods: vec![group(SecurityMethod::Rdh, &[])],
    };
    assert!(security.encode(&mut out, 1).is_err());
    assert!(to_body(&security).is_err());
    let compression = Hikpv1 {
        reference: 4,
        methods: vec![group(CompressionMethod::Deflate, &[1000])],
    };
    assert!(compression.encode(&mut out, 1).is_err());
    assert!(to_body(&compression).is_err());
    assert_eq!(bytes, b"prefix");
}
