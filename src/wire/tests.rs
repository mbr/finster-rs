//! Tests for wire format parsing and serialization.

use super::{
    ParseError, ParsedSegment, RawDe, RawSegment, parse_segments, serialize_segments,
    writer::MessageWriter,
};

#[test]
fn parses_simple_segment() {
    let input = b"HNHBK:1:3+data'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(
        result,
        vec![RawSegment::from_slices(&[
            &[b"HNHBK", b"1", b"3"],
            &[b"data"]
        ])]
    );
}

#[test]
fn handles_escaped_delimiters() {
    let input = b"a?+b?:c?'d??e'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a+b:c'd?e"]])]);
}

#[test]
fn parses_binary_data() {
    let input = b"prefix+@5@hello+suffix'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(
        result,
        vec![RawSegment::from_slices(&[
            &[b"prefix"],
            &[b"hello"],
            &[b"suffix"]
        ])]
    );
}

#[test]
fn binary_data_preserves_delimiters() {
    let input = b"@7@a+b:c'd'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a+b:c'd"]])]);
}

#[test]
fn error_on_unterminated_escape() {
    let input = b"abc?";
    let result = parse_segments(input);
    assert_eq!(result, Err(ParseError::UnterminatedEscape));
}

#[test]
fn error_on_invalid_binary_length() {
    let input = b"@12x@data'";
    let result = parse_segments(input);
    assert_eq!(result, Err(ParseError::InvalidBinaryLength));
}

#[test]
fn error_on_unterminated_binary_length() {
    let input = b"@123";
    let result = parse_segments(input);
    assert_eq!(result, Err(ParseError::UnterminatedBinaryLength));
}

#[test]
fn error_on_truncated_binary_data() {
    let input = b"@10@hello";
    let result = parse_segments(input);
    assert_eq!(
        result,
        Err(ParseError::TruncatedBinaryData {
            expected: 10,
            got: 5
        })
    );
}

#[test]
fn parses_multiple_segments() {
    let input = b"SEG1:1:2'SEG2:3:4+data'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(
        result,
        vec![
            RawSegment::from_slices(&[&[b"SEG1", b"1", b"2"]]),
            RawSegment::from_slices(&[&[b"SEG2", b"3", b"4"], &[b"data"]]),
        ]
    );
}

#[test]
fn handles_empty_elements() {
    let input = b"a::b++c'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(
        result,
        vec![RawSegment::from_slices(&[&[b"a", b"", b"b"], &[], &[b"c"]])]
    );
}

#[test]
fn parses_zero_length_binary() {
    let input = b"a:@0@'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a", b""]])]);
}

#[test]
fn error_on_empty_binary_length() {
    let input = b"@@'";
    let result = parse_segments(input);
    assert_eq!(result, Err(ParseError::InvalidBinaryLength));
}

#[test]
fn error_on_trailing_data() {
    let input = b"SEG:1:1'trailing";
    let result = parse_segments(input);
    assert_eq!(result, Err(ParseError::TrailingData));
}

#[test]
fn preserves_trailing_empty_de() {
    let input = b"a:+'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(result, vec![RawSegment::from_slices(&[&[b"a", b""], &[]])]);
}

#[test]
fn leading_colon_produces_two_empty_des() {
    let input = b":+'";
    let result = parse_segments(input).expect("parse failed");
    assert_eq!(result, vec![RawSegment::from_slices(&[&[b"", b""], &[]])]);
}

#[test]
fn error_on_binary_data_too_large() {
    let input = b"@104857601@";
    let result = parse_segments(input);
    assert_eq!(result, Err(ParseError::BinaryDataTooLarge));
}

#[test]
fn serialize_simple_segment() {
    let segments = vec![RawSegment::from_slices(&[
        &[b"HNHBK", b"1", b"3"],
        &[b"data"],
    ])];
    assert_eq!(serialize_segments(&segments), b"HNHBK:1:3+data'");
}

#[test]
fn serialize_escapes_metacharacters() {
    let segments = vec![RawSegment::from_slices(&[&[b"a+b:c'd?e@1@x"]])];
    let encoded = serialize_segments(&segments);
    assert_eq!(encoded, b"a?+b?:c?'d??e?@1?@x'");
    assert_eq!(parse_segments(&encoded).expect("valid wire data"), segments);
}

/// Distinguishes literal binary markers in text from markers in binary payloads.
#[test]
fn typed_writer_escapes_text_only() {
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .segment("HKIDN", 1, 1)
        .expect("valid header")
        .deg()
        .de(b"@1@x".as_slice())
        .de_binary(b"@1@x");
    assert_eq!(out, b"HKIDN:1:1+?@1?@x:@4@@1@x'");
}

#[test]
fn serialize_empty_elements() {
    let segments = vec![RawSegment::from_slices(&[&[b"a", b"", b"b"], &[], &[b"c"]])];
    assert_eq!(serialize_segments(&segments), b"a::b++c'");
}

#[test]
fn serialize_trailing_empty_de() {
    let segments = vec![RawSegment::from_slices(&[&[b"a", b""], &[]])];
    assert_eq!(serialize_segments(&segments), b"a:+'");
}

#[test]
fn serialize_leading_empty_des() {
    let segments = vec![RawSegment::from_slices(&[&[b"", b""], &[]])];
    assert_eq!(serialize_segments(&segments), b":+'");
}

#[test]
fn serialize_multiple_segments() {
    let segments = vec![
        RawSegment::from_slices(&[&[b"SEG1", b"1", b"2"]]),
        RawSegment::from_slices(&[&[b"SEG2", b"3", b"4"], &[b"data"]]),
    ];
    assert_eq!(serialize_segments(&segments), b"SEG1:1:2'SEG2:3:4+data'");
}

#[test]
fn write_binary_format() {
    let de = RawDe::from_slice(b"hello");
    let mut out = Vec::new();
    de.write_binary(&mut out);
    assert_eq!(out, b"@5@hello");

    let de_with_delims = RawDe::from_slice(b"a+b:c'd");
    let mut out = Vec::new();
    de_with_delims.write_binary(&mut out);
    assert_eq!(out, b"@7@a+b:c'd");
}

#[test]
fn round_trip_preserves_structure() {
    for input in [
        &b"HNHBK:1:3+data'"[..],
        b"a?+b?:c?'d??e'",
        b"a::b++c'",
        b"SEG1:1:2'SEG2:3:4+data'",
    ] {
        let parsed = parse_segments(input).expect("parse failed");
        let serialized = serialize_segments(&parsed);
        assert_eq!(serialized, input);
        let reparsed = parse_segments(&serialized).expect("reparse failed");
        assert_eq!(reparsed, parsed);
    }
}

#[test]
fn round_trip_binary_produces_escaped() {
    let input = b"@7@a+b:c'd'";
    let parsed = parse_segments(input).expect("parse failed");
    let serialized = serialize_segments(&parsed);
    assert_eq!(serialized, b"a?+b?:c?'d'");
    let reparsed = parse_segments(&serialized).expect("reparse failed");
    assert_eq!(reparsed, parsed);
}

/// Checks the H.1.2 and H.1.5 positional examples without relying on a schema.
#[test]
fn retains_internal_and_optional_trailing_placeholders() {
    for (wire, expected) in [
        (
            &b"H+1+1++++2+2'"[..],
            RawSegment::from_slices(&[&[b"H"], &[b"1"], &[b"1"], &[], &[], &[], &[b"2"], &[b"2"]]),
        ),
        (
            b"H+DE+GD:GD+GD:::GD'",
            RawSegment::from_slices(&[
                &[b"H"],
                &[b"DE"],
                &[b"GD", b"GD"],
                &[b"GD", b"", b"", b"GD"],
            ]),
        ),
        (
            b"H+DE+GD:+GD:::++'",
            RawSegment::from_slices(&[
                &[b"H"],
                &[b"DE"],
                &[b"GD", b""],
                &[b"GD", b"", b"", b""],
                &[],
                &[],
            ]),
        ),
        (
            b"H+DE+GD+GD'",
            RawSegment::from_slices(&[&[b"H"], &[b"DE"], &[b"GD"], &[b"GD"]]),
        ),
    ] {
        let parsed = parse_segments(wire).expect("valid omission sequence");
        assert_eq!(parsed, [expected]);
        assert_eq!(serialize_segments(&parsed), wire);
    }
}

/// Checks that binary lengths count octets and delimiters resume after the payload.
#[test]
fn all_octets_in_binary_and_escaped_output() {
    let payload: Vec<u8> = (0..=255).collect();
    let mut wire = b"H+left:".to_vec();
    RawDe(payload.clone()).write_binary(&mut wire);
    assert_eq!(&wire[7..12], b"@256@");
    assert_eq!(&wire[12..], payload);
    wire.extend_from_slice(b":right'J+?@0?@'");
    let parsed = parse_segments(&wire).expect("valid binary");
    assert_eq!(
        parsed,
        [
            RawSegment::from_slices(&[&[b"H"], &[b"left", &payload, b"right"]]),
            RawSegment::from_slices(&[&[b"J"], &[b"@0@"]]),
        ]
    );
    let escaped = serialize_segments(&parsed);
    assert_eq!(
        parse_segments(&escaped).expect("valid escaped bytes"),
        parsed
    );
}

/// Distinguishes an explicit zero-byte value from a skipped position on input.
#[test]
fn empty_binary_counts_as_a_present_element() {
    let parsed = parse_segments(b"H++@0@+@0@:@0@'").expect("valid empty values");
    assert_eq!(
        parsed,
        [RawSegment::from_slices(&[
            &[b"H"],
            &[],
            &[b""],
            &[b"", b""]
        ])]
    );
    assert_eq!(serialize_segments(&parsed), b"H+++:'");
}

/// Rejects attempts to concatenate binary data with another value in one DE.
#[test]
fn binary_requires_element_boundaries() {
    for wire in [
        &b"H+x@1@y'"[..],
        b"H+??@0@'",
        b"H+@1@xy'",
        b"H+@0@?+'",
        b"H+@1@x@1@y'",
    ] {
        assert_eq!(
            parse_segments(wire),
            Err(ParseError::MixedBinaryElement),
            "{wire:?}"
        );
    }
}

/// Checks malformed length fields without allocating their declared payloads.
#[test]
fn rejects_signed_overflowing_and_truncated_lengths() {
    for wire in [
        &b"@+1@x'"[..],
        b"@-1@x'",
        b"@ 1@x'",
        b"@999999999999999999999999999999@'",
    ] {
        assert_eq!(parse_segments(wire), Err(ParseError::InvalidBinaryLength));
    }
    let limit = super::MAX_BINARY_LENGTH;
    assert_eq!(
        parse_segments(format!("@{limit}@'").as_bytes()),
        Err(ParseError::TruncatedBinaryData {
            expected: limit,
            got: 1
        })
    );
}

/// Requires a real segment terminator even after empty or delimiter-like data.
#[test]
fn escaped_or_binary_apostrophe_does_not_terminate() {
    for wire in [&b"H+?'"[..], b"H+@1@'", b"H'@0@", b"H+", b"H:"] {
        assert_eq!(
            parse_segments(wire),
            Err(ParseError::TrailingData),
            "{wire:?}"
        );
    }
}

/// Rejects a release character before ordinary text and non-ASCII bytes.
#[test]
fn rejects_non_syntax_escapes() {
    for wire in [&b"H+?A'"[..], b"H+?\xff'"] {
        assert_eq!(parse_segments(wire), Err(ParseError::InvalidEscape));
    }
}

#[test]
fn parsed_segment_extracts_header_fields() {
    let raw = RawSegment::from_slices(&[&[b"HNHBK", b"1", b"3"], &[b"000000000123"]]);
    let seg = ParsedSegment::from_raw(raw).expect("valid segment");

    assert_eq!(seg.seg_type(), "HNHBK");
    assert_eq!(seg.seg_num(), 1);
    assert_eq!(seg.version(), 3);
    assert_eq!(seg.reference(), None);
}

#[test]
fn parsed_segment_extracts_optional_reference() {
    let raw = RawSegment::from_slices(&[&[b"HIRMS", b"3", b"2", b"2"]]);
    let seg = ParsedSegment::from_raw(raw).expect("valid segment");

    assert_eq!(seg.seg_type(), "HIRMS");
    assert_eq!(seg.reference(), Some(2));
}

#[test]
fn parsed_segment_error_on_missing_header() {
    let raw = RawSegment(vec![]);
    assert_eq!(
        ParsedSegment::from_raw(raw),
        Err(ParseError::MissingSegmentHeader)
    );
}

#[test]
fn parsed_segment_error_on_incomplete_header() {
    let raw = RawSegment::from_slices(&[&[b"HNHBK", b"1"]]);
    assert_eq!(
        ParsedSegment::from_raw(raw),
        Err(ParseError::InvalidOrMissingSegmentVersion)
    );
}

#[test]
fn parsed_segment_error_on_invalid_seg_num() {
    let raw = RawSegment::from_slices(&[&[b"HNHBK", b"abc", b"3"]]);
    assert_eq!(
        ParsedSegment::from_raw(raw),
        Err(ParseError::InvalidOrMissingSegmentNumber)
    );
}

#[test]
fn parsed_segment_error_on_invalid_version() {
    let raw = RawSegment::from_slices(&[&[b"HNHBK", b"1", b""]]);
    assert_eq!(
        ParsedSegment::from_raw(raw),
        Err(ParseError::InvalidOrMissingSegmentVersion)
    );
}

#[test]
fn parsed_segment_accesses_deg_and_de() {
    let raw = RawSegment::from_slices(&[&[b"HKIDN", b"1", b"1"], &[b"foo", b"bar"], &[b"baz"]]);
    let seg = ParsedSegment::from_raw(raw).expect("valid segment");

    assert_eq!(seg.de(0, 0), Some(b"foo".as_slice()));
    assert_eq!(seg.de(0, 1), Some(b"bar".as_slice()));
    assert_eq!(seg.de(1, 0), Some(b"baz".as_slice()));
    assert_eq!(seg.de(2, 0), None);
}
