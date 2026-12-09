//! Independent wire fixtures for the FinTS 3.0 statement-response tables.

use finster::{
    field::business::encode,
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hikan6, Hivmk1},
    },
    wire::ParsedSegment,
};

/// Parses one wire fixture without reconstructing it through the writer.
fn parse(bytes: &[u8]) -> ParsedSegment {
    let [seg] = parse_message(bytes)
        .expect("valid wire framing")
        .try_into()
        .expect("one segment");
    seg
}

/// Distinguishes a framed empty pending statement from an absent document.
#[test]
fn empty_pending_statement_after_opaque_booked_data() {
    let wire = b"HIKAN:5:6:2+@7@\x00\xff@'?:++@0@'";
    let expected = Hikan6 {
        booked: b"\x00\xff@'?:+".to_vec(),
        pending: Some(vec![]),
    };
    assert_eq!(
        parse(wire).decode_as::<Hikan6>().expect("response"),
        expected
    );
    assert_eq!(
        encode(&expected, 5, Some(2)).expect("encode response"),
        wire
    );
}

/// Rejects misplaced, unframed, and surplus documents.
#[test]
fn malformed_statement_bodies_are_not_fallback_layouts() {
    fn invalid<T: SegmentPayload>(wire: &[u8]) {
        assert!(matches!(
            parse(wire).decode_as::<T>(),
            Err(DecodeError::Payload(_))
        ));
    }
    invalid::<Hikan6>(b"HIKAN:4:6:2++@2@ok'");
    invalid::<Hikan6>(b"HIKAN:4:6:2+?@2?@ok'");
    invalid::<Hikan6>(b"HIKAN:4:6:2+@2@ok+ok'");
    invalid::<Hivmk1>(b"HIVMK:4:1:2+@2@ok+@1@x'");
}
