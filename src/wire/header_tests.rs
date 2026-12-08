//! Segment header conformance cases from the FinTS 3.0 Formals.

use super::{ParseError, ParsedSegment, RawSegment, parse_segments, validate_segment_header};
use crate::parse_message;

/// Parses one header DEG in isolation, without applying a segment body schema.
fn header(fields: &[&[u8]]) -> Result<ParsedSegment, ParseError> {
    ParsedSegment::from_raw(RawSegment::from_slices(&[fields]))
}

#[test]
fn decodes_formals_headers_without_confusing_body_fields_for_references() {
    // H.2.1, E.2/E.3 and B.8 exercise different uses of the same header.
    let input = b"HIKAZ:5:1:3'HIUPA:7:4:4+USER+0'HIUPD:8:6:4+ACCOUNT::280'HNVSK:998:3+PIN:1'HNVSD:999:1+@2@ab'";
    let segments = parse_segments(input).expect("valid wire syntax");
    let parsed = segments
        .into_iter()
        .map(ParsedSegment::from_raw)
        .collect::<Result<Vec<_>, _>>()
        .expect("valid headers");
    let headers: Vec<_> = parsed
        .iter()
        .map(|s| (s.seg_type(), s.seg_num(), s.version(), s.reference()))
        .collect();
    assert_eq!(
        headers,
        [
            ("HIKAZ", 5, 1, Some(3)),
            ("HIUPA", 7, 4, Some(4)),
            ("HIUPD", 8, 6, Some(4)),
            ("HNVSK", 998, 3, None),
            ("HNVSD", 999, 1, None),
        ]
    );
    assert_eq!(parsed[0].deg(0), None);
    assert_eq!(parsed[2].de(0, 2), Some(b"280".as_slice()));
    assert_eq!(parsed[4].de(0, 0), Some(b"ab".as_slice()));
}

#[test]
fn omitted_and_empty_references_are_equivalent_but_extra_fields_are_not() {
    for input in [b"HKEND:1:1+ID'".as_slice(), b"HKEND:1:1:+ID'"] {
        let raw = parse_segments(input).expect("valid syntax").remove(0);
        let parsed = ParsedSegment::from_raw(raw).expect("valid header");
        assert_eq!(parsed.reference(), None);
        assert_eq!(parsed.de(0, 0), Some(b"ID".as_slice()));
    }
    for (reference, extra) in [(b"".as_slice(), b"".as_slice()), (b"", b"1"), (b"3", b"4")] {
        assert_eq!(
            header(&[b"HIRMS", b"1", b"1", reference, extra]),
            Err(ParseError::UnexpectedSegmentHeaderField)
        );
    }
}

#[test]
fn checks_identifiers_without_requiring_a_known_business_transaction() {
    for id in [
        b"BKZZZ".as_slice(),
        b"DKZZZ",
        b"GKZZZ",
        b"HK ABC",
        b"VKZZZ",
        b"X",
        b"XK1Q9S",
    ] {
        let seg = header(&[id, b"999", b"999", b"999"]).expect("valid header");
        assert_eq!(seg.seg_type().as_bytes(), id);
        assert_eq!(
            (seg.seg_num(), seg.version(), seg.reference()),
            (999, 999, Some(999))
        );
    }
    for id in [
        b"".as_slice(),
        b"H123456",
        b"HkABC",
        b"HKABC ",
        b"IKABC",
        b"AKABC",
        b"1KABC",
        b"HK\xfc",
        b"HK\xa0",
        b" HKIDN",
        b"H\0",
        b"H\n",
        b"\xff",
    ] {
        assert_eq!(
            header(&[id, b"1", b"1"]),
            Err(ParseError::InvalidOrMissingSegmentType),
            "{id:?}"
        );
    }
}

#[test]
fn header_length_is_measured_in_unescaped_latin1_bytes() {
    let parsed = parse_message(b"HI\xdc?:?@??:1:1'").expect("six-byte identifier");
    assert_eq!(parsed[0].seg_type(), "HI\u{dc}:@?");
    assert_eq!(
        parse_message(b"HI\xdc?:?@??S:1:1'"),
        Err(ParseError::InvalidOrMissingSegmentType)
    );
}

#[test]
fn transmitted_binary_fields_are_not_text_even_when_their_values_match() {
    for input in [
        b"@5@HIRMS:2:2:1'".as_slice(),
        b"HIRMS:@1@2:2:1'",
        b"HIRMS:2:@1@2:1'",
        b"HIRMS:2:2:@1@1'",
        b"HIRMS:2:2:@0@'",
        b"HNVSD:999:1+@2@ab'HIRMS:2:@1@2:1'",
    ] {
        assert_eq!(
            parse_message(input),
            Err(ParseError::BinarySegmentHeaderField)
        );
        assert!(
            parse_segments(input).is_ok(),
            "raw lexer must remain untyped"
        );
    }
    let parsed = parse_message(b"HNVSD:999:1+@4@?'+:'").expect("binary body");
    assert_eq!(parsed[0].de(0, 0), Some(b"?'+:".as_slice()));
}

#[test]
fn checks_num_syntax_in_every_header_position() {
    for bad in [
        b"00".as_slice(),
        b"01",
        b"000",
        b"1000",
        b"65535",
        b"+1",
        b"-1",
        b" 1",
        b"1 ",
        b"1A",
        b"\xff",
    ] {
        assert_eq!(
            header(&[b"HIRMS", bad, b"1"]),
            Err(ParseError::InvalidOrMissingSegmentNumber),
            "{bad:?}"
        );
        assert_eq!(
            header(&[b"HIRMS", b"1", bad]),
            Err(ParseError::InvalidOrMissingSegmentVersion),
            "{bad:?}"
        );
        assert_eq!(
            header(&[b"HIRMS", b"1", b"1", bad]),
            Err(ParseError::InvalidSegmentReference),
            "{bad:?}"
        );
    }
    for bad in [b"".as_slice(), b"0"] {
        assert_eq!(
            header(&[b"HIRMS", bad, b"1"]),
            Err(ParseError::InvalidOrMissingSegmentNumber)
        );
    }
    assert_eq!(
        header(&[b"HIRMS", b"1", b"1", b"0"]),
        Err(ParseError::InvalidSegmentReference)
    );
    assert_eq!(
        header(&[b"HIRMS", b"1", b"0"])
            .expect("no minimum version in G")
            .version(),
        0
    );
}

#[test]
fn typed_header_numbers_must_fit_the_wire_width() {
    for n in [1000, u16::MAX] {
        assert_eq!(
            validate_segment_header("HNHBK", n, 3, None),
            Err(ParseError::InvalidOrMissingSegmentNumber)
        );
        assert_eq!(
            validate_segment_header("HNHBK", 1, n, None),
            Err(ParseError::InvalidOrMissingSegmentVersion)
        );
        assert_eq!(
            validate_segment_header("HIRMS", 2, 2, Some(n)),
            Err(ParseError::InvalidSegmentReference)
        );
    }
}
