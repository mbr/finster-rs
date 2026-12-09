//! Segment header conformance cases from the FinTS 3.0 Formals.

use super::{ParseError, validate_segment_header};
use crate::parse_message;

/// Decodes references only from the header and counts unescaped Latin-1 bytes.
#[test]
fn decodes_common_headers_without_a_body_schema() {
    let parsed = parse_message(b"HI\xdc?:?@??:999:0:999'HNVSK:998:3+PIN:1'HKEND:1:1:+ID'")
        .expect("valid headers");
    let headers: Vec<_> = parsed
        .iter()
        .map(|s| (s.seg_type(), s.seg_num(), s.version(), s.reference()))
        .collect();
    assert_eq!(
        headers,
        [
            ("HI\u{dc}:@?", 999, 0, Some(999)),
            ("HNVSK", 998, 3, None),
            ("HKEND", 1, 1, None)
        ]
    );
}

/// Checks transmitted header syntax before assigning semantic fields.
#[test]
fn rejects_invalid_header_fields() {
    for (wire, error) in [
        (
            b"IKABC:1:1'".as_slice(),
            ParseError::InvalidOrMissingSegmentType,
        ),
        (b"HK\xfc:1:1'", ParseError::InvalidOrMissingSegmentType),
        (b"HKABC :1:1'", ParseError::InvalidOrMissingSegmentType),
        (
            b"HI\xdc?:?@??S:1:1'",
            ParseError::InvalidOrMissingSegmentType,
        ),
        (b"H?I:1:1'", ParseError::InvalidEscape),
        (b"HIRMS:0:1'", ParseError::InvalidOrMissingSegmentNumber),
        (b"HIRMS:01:1'", ParseError::InvalidOrMissingSegmentNumber),
        (b"HIRMS:1'", ParseError::InvalidOrMissingSegmentVersion),
        (b"HIRMS:1:?+1'", ParseError::InvalidOrMissingSegmentVersion),
        (b"HIRMS:1:1000'", ParseError::InvalidOrMissingSegmentVersion),
        (b"HIRMS:1:1:0'", ParseError::InvalidSegmentReference),
        (b"HIRMS:1:1::'", ParseError::UnexpectedSegmentHeaderField),
    ] {
        assert_eq!(parse_message(wire), Err(error), "{wire:?}");
    }
}

/// Rejects binary framing independently of the decoded field contents.
#[test]
fn requires_text_in_every_header_position() {
    for input in [
        b"@5@HIRMS:2:2:1'".as_slice(),
        b"HIRMS:@1@2:2:1'",
        b"HIRMS:2:@1@2:1'",
        b"HIRMS:2:2:@1@1'",
        b"HNVSD:999:1+@2@ab'HIRMS:2:2:@0@'",
    ] {
        assert_eq!(
            parse_message(input),
            Err(ParseError::BinarySegmentHeaderField),
            "{input:?}"
        );
    }
}

/// Rejects outgoing typed numbers too wide for their header positions.
#[test]
fn typed_header_numbers_must_fit_the_wire_width() {
    for (number, version, reference, error) in [
        (1000, 3, None, ParseError::InvalidOrMissingSegmentNumber),
        (1, 1000, None, ParseError::InvalidOrMissingSegmentVersion),
        (1, 3, Some(1000), ParseError::InvalidSegmentReference),
    ] {
        assert_eq!(
            validate_segment_header("HNHBK", number, version, reference),
            Err(error)
        );
    }
}
