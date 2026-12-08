//! Independent archived layouts transcribed from PIN/TAN E.1's format tables.

use finster::{
    parse_message,
    security::{
        SecurityError,
        legacy_tan::{self, LegacyTan},
    },
    wire::writer::MessageWriter,
};
use sec::Secret;

/// Parses one synthetic complete segment, retaining the original binary tags.
fn decoded(bytes: &[u8]) -> Result<LegacyTan, SecurityError> {
    let segments = parse_message(bytes).expect("valid wire fixture");
    legacy_tan::decode(&segments[0])
}

/// Checks that the archived fields occupy exactly their documented positions.
#[test]
fn archived_requests_match_independent_wire_layouts() {
    let cases: &[&[u8]] = &[
        b"HKTAN:7:1+1+@3@\x00'+++list+J+private?+info'",
        b"HKTAN:7:1+3++ref'",
        b"HKTAN:7:1+4'",
        b"HKTAN:7:2+1+++list+J++12+alpha:bravo'",
        b"HKTAN:7:3+2++private-ref++N+J+++reader'",
        b"HKTAN:7:4+1++++N++DE02120300000000202051:BYLADEM1001+1+arg+reader'",
        b"HKTAN:7:5+1+HKCCS+DE02120300000000202051:BYLADEM1001+@2@\x00\xff+private-ref+list+N++DE02120300000000202051:BYLADEM1001+1+x:y+reader'",
    ];
    for &bytes in cases {
        let value = decoded(bytes).expect("archived request");
        assert!(matches!(value, LegacyTan::Request(_)));
        assert!(!format!("{value:?}").contains("private"));
        let mut out = Vec::new();
        value
            .write_to(7, None, &mut MessageWriter::new(&mut out))
            .expect("write request");
        assert_eq!(out, bytes);
    }
}

/// Checks response-specific fields, including the shifted expiry group in v4.
#[test]
fn archived_responses_match_independent_wire_layouts() {
    let cases: &[&[u8]] = &[
        b"HITAN:9:1:7+1+@1@'+ref+private challenge+20240229:235959+list+extra'",
        b"HITAN:9:2:7+2++private-ref++++compare'",
        b"HITAN:9:3:7+3++ref+private challenge++list++reader'",
        b"HITAN:9:4:7+4++ref+private challenge+@4@\x00'+:+20240229:235959+list++reader'",
        b"HITAN:9:5:7+2++private-ref+++20250101:010203+list+compare+reader'",
    ];
    for &bytes in cases {
        let value = decoded(bytes).expect("archived response");
        assert!(matches!(value, LegacyTan::Response(_)));
        assert!(!format!("{value:?}").contains("private"));
        let mut out = Vec::new();
        value
            .write_to(9, Some(7), &mut MessageWriter::new(&mut out))
            .expect("write response");
        assert_eq!(out, bytes);
    }
}

/// Checks the E.1 header-reference rule independently of the payload fields.
#[test]
fn each_version_forbids_request_references_and_requires_response_references() {
    for version in 1..=5 {
        let request = decoded(format!("HKTAN:7:{version}+4'").as_bytes()).expect("valid request");
        let response =
            decoded(format!("HITAN:9:{version}:7+2++order'").as_bytes()).expect("valid response");
        for invalid in [
            format!("HKTAN:7:{version}:1+4'"),
            format!("HITAN:9:{version}+2++order'"),
        ] {
            assert!(
                matches!(decoded(invalid.as_bytes()), Err(SecurityError::Field(_))),
                "{invalid}"
            );
        }
        let mut bytes = b"prefix".to_vec();
        for (payload, reference) in [(request, Some(1)), (response, None)] {
            assert!(matches!(
                payload.write_to(9, reference, &mut MessageWriter::new(&mut bytes)),
                Err(SecurityError::Field(_))
            ));
            assert_eq!(bytes, b"prefix");
        }
    }
}

/// Measures challenge limits in Latin-1 bytes, not UTF-8 bytes.
#[test]
fn challenge_lengths_follow_the_segment_version() {
    for (version, limit) in [(1, 256), (2, 999), (3, 999), (4, 2048), (5, 2048)] {
        let mut bytes = format!("HITAN:2:{version}:1+1+++").into_bytes();
        bytes.extend(std::iter::repeat_n(0xe4, limit));
        bytes.push(b'\'');
        let LegacyTan::Response(response) = decoded(&bytes).expect("challenge at limit") else {
            panic!("expected HITAN")
        };
        assert_eq!(
            response
                .challenge
                .expect("challenge")
                .reveal()
                .chars()
                .count(),
            limit
        );
        bytes.insert(bytes.len() - 1, 0xe4);
        assert!(decoded(&bytes).is_err());
    }
}

/// Validates new or modified payloads before appending any bytes.
#[test]
fn writer_rejects_fields_for_the_wrong_version() {
    let mut request = decoded(b"HKTAN:3:3+2++private-ref++N+J+++reader'").expect("v3 request");
    let LegacyTan::Request(r) = &mut request else {
        panic!("expected HKTAN")
    };
    assert_eq!(r.cancel, Some(true));
    assert_eq!(
        r.order_reference.as_ref().expect("reference").reveal(),
        "private-ref"
    );
    r.version = 2;
    let mut response = decoded(b"HITAN:4:2:3+2++ref++++compare'").expect("v2 response");
    let LegacyTan::Response(r) = &mut response else {
        panic!("expected HITAN")
    };
    assert_eq!(
        r.ben.as_ref().expect("confirmation code").reveal(),
        "compare"
    );
    r.order_hash = Some(Secret::new(vec![0]));
    let mut out = b"prefix".to_vec();
    for (invalid, reference) in [(request, None), (response, Some(1))] {
        assert!(
            invalid
                .write_to(3, reference, &mut MessageWriter::new(&mut out))
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }
}

/// Checks structural, version-specific and process-dependent exclusions.
#[test]
fn rejects_mismatched_archived_fields() {
    let cases: &[&[u8]] = &[
        b"HKTAN:1:1+1+private+++J'",             // Text in a binary slot.
        b"HKTAN:1:1+1++ref++N'",                 // Reference forbidden only in v1 here.
        b"HKTAN:1:1+3++ref++N'",                 // No further-TAN flag for process 3.
        b"HKTAN:1:2+2++ref++N++1'",              // Class outside process 1.
        b"HKTAN:1:2+2++ref++N+1'",               // Not a J/N value.
        b"HKTAN:1:2+2++ref++N+++x+reader'",      // Extra group.
        b"HKTAN:2:3:1+4'",                       // No header reference on a customer request.
        b"HKTAN:1:3+@1@4'",                      // Code encoded as binary.
        b"HKTAN:1:4+1++++N+++01'",               // Noncanonical num.
        b"HKTAN:1:5+1+++++++N'",                 // Missing order type and misplaced flag.
        b"HITAN:2:1:1+1+++challenge+++x:y'",     // Scalar width.
        b"HITAN:2:2:1+1+++challenge+++compare'", // BEN not for process 1.
        b"HITAN:2:3:1+2++'",                     // Missing mandatory reference.
        b"HITAN:2:4:1+4++ref+challenge+@0@'",    // Empty framed binary.
        b"HITAN:2:4:1+4++ref+challenge++20230229:123456'", // Invalid date.
        b"HITAN:2:5:1+S++ref'",                  // Status polling is not an archived process.
        b"HITAN:2:5:1+4++ref+challenge++20240101'", // Incomplete expiry.
    ];
    for &bytes in cases {
        assert!(
            matches!(
                decoded(bytes),
                Err(SecurityError::Field(_)) | Err(SecurityError::Write(_))
            ),
            "{bytes:?}"
        );
    }
    for &bytes in &[&b"HKTAN:1:6+4'"[..], b"HITANS:1:5+1'"] {
        assert!(matches!(decoded(bytes), Err(SecurityError::Unsupported)));
    }
}
