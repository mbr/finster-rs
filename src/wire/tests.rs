//! Message parsing tests independent of segment body schemas.

use super::{MAX_BINARY_LENGTH, ParseError};
use crate::parse_message;

/// Checks binary framing and escaped text against the original payloads.
#[test]
fn binary_consumes_exactly_its_octets() {
    let payload: Vec<u8> = (0..=255).collect();
    let wire = [
        b"HNVSD:999:1+left:@256@".as_slice(),
        &payload,
        b":right'HIRMS:2:2+left:?+?:?'???@'",
    ]
    .concat();
    let parsed = parse_message(&wire).expect("valid message");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].de(0, 0), Some(b"left".as_slice()));
    assert_eq!(parsed[0].de(0, 1), Some(payload.as_slice()));
    assert!(parsed[0].is_binary(0, 1));
    assert_eq!(parsed[0].de(0, 2), Some(b"right".as_slice()));
    assert!(!parsed[0].is_binary(0, 2));
    assert_eq!(parsed[1].de(0, 1), Some(b"+:'?@".as_slice()));
    assert!(!parsed[1].is_binary(0, 1));
}

/// Distinguishes absent groups, omitted positions, and present empty binaries.
#[test]
fn preserves_empty_and_trailing_positions() {
    let parsed = parse_message(b"HIRMS:2:2++@0@+:a::@0@:+'").expect("valid placeholders");
    let seg = &parsed[0];
    assert_eq!(seg.deg(0), Some([].as_slice()));
    assert_eq!(seg.de(1, 0), Some(b"".as_slice()));
    assert!(seg.is_binary(1, 0));
    let group = seg.deg(2).expect("explicit positions");
    assert_eq!(group, [b"".as_slice(), b"a", b"", b"", b""]);
    for i in 0..group.len() {
        assert_eq!(seg.is_binary(2, i), i == 3);
    }
    assert_eq!(seg.deg(3), Some([].as_slice()));
    assert_eq!(seg.deg(4), None);
}

/// Checks malformed values and requires an unescaped segment terminator.
#[test]
fn rejects_malformed_body_fields() {
    for (wire, error) in [
        (b"HIRMS:2:2+?".as_slice(), ParseError::UnterminatedEscape),
        (b"HIRMS:2:2+?A'", ParseError::InvalidEscape),
        (b"HIRMS:2:2+@@'", ParseError::InvalidBinaryLength),
        (b"HIRMS:2:2+@+1@x'", ParseError::InvalidBinaryLength),
        (
            b"HIRMS:2:2+@999999999999999999999999@'",
            ParseError::InvalidBinaryLength,
        ),
        (b"HIRMS:2:2+@12", ParseError::UnterminatedBinaryLength),
        (b"HIRMS:2:2+x@1@y'", ParseError::MixedBinaryElement),
        (b"HIRMS:2:2+@0@x'", ParseError::MixedBinaryElement),
        (b"HIRMS:2:2+@0@@0@'", ParseError::MixedBinaryElement),
        (b"HIRMS:2:2+?'", ParseError::TrailingData),
        (b"HIRMS:2:2+@1@'", ParseError::TrailingData),
        (b"HIRMS:2:2'HIUPA:3:4+", ParseError::TrailingData),
    ] {
        assert_eq!(parse_message(wire), Err(error), "{wire:?}");
    }
}

/// Checks the declared length boundary without allocating a large payload.
#[test]
fn checks_binary_size_before_consuming_payload() {
    assert_eq!(
        parse_message(b"HNVSD:999:1+@104857600@x"),
        Err(ParseError::TruncatedBinaryData {
            expected: MAX_BINARY_LENGTH,
            got: 1
        })
    );
    assert_eq!(
        parse_message(b"HNVSD:999:1+@104857601@"),
        Err(ParseError::BinaryDataTooLarge)
    );
}
