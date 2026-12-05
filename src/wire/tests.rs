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
        .segment("SEG", 1, 1)
        .deg()
        .de("@1@x")
        .de_binary(b"@1@x");
    assert_eq!(out, b"SEG:1:1+?@1?@x:@4@@1@x'");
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
    let raw = RawSegment::from_slices(&[&[b"SEG", b"1", b"1"], &[b"foo", b"bar"], &[b"baz"]]);
    let seg = ParsedSegment::from_raw(raw).expect("valid segment");

    assert_eq!(seg.de(0, 0), Some(b"foo".as_slice()));
    assert_eq!(seg.de(0, 1), Some(b"bar".as_slice()));
    assert_eq!(seg.de(1, 0), Some(b"baz".as_slice()));
    assert_eq!(seg.de(2, 0), None);
}
