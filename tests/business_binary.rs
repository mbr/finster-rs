//! Independent wire fixtures for the FinTS 3.0 statement-response tables.

use std::fmt::Debug;

use finster::{
    business::{
        Error,
        binary::{Hikan6, Hikan7, Hikaz6, Hikaz7, Hivmk1},
        encode,
    },
    parse_message,
    segments::{DecodeError, SegmentPayload},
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

/// Checks the layouts from the bank-response tables in C.2.1.1.1, .2 and .5.
#[test]
fn statement_responses_match_literal_wire_in_both_directions() {
    fn check<T: SegmentPayload<DecodeError = Error> + Debug + PartialEq>(wire: &[u8], expected: T) {
        let seg = parse(wire);
        assert_eq!(seg.decode_as::<T>().expect("valid response"), expected);
        assert_eq!(
            encode(&expected, 5, seg.reference()).expect("encode response"),
            wire
        );
    }
    check(
        b"HIKAZ:5:6:2+@7@\x00\xff@'?:+'",
        Hikaz6 {
            booked: b"\x00\xff@'?:+".to_vec(),
            pending: None,
        },
    );
    check(
        b"HIKAZ:5:7:2+@8@:20:TEST+@4@\r\n:+'",
        Hikaz7 {
            booked: b":20:TEST".to_vec(),
            pending: Some(b"\r\n:+".to_vec()),
        },
    );
    check(
        b"HIKAN:5:6:2+@1@A+@0@'",
        Hikan6 {
            booked: b"A".to_vec(),
            pending: Some(vec![]),
        },
    );
    check(
        b"HIKAN:5:7:2+@2@?:'",
        Hikan7 {
            booked: b"?:".to_vec(),
            pending: None,
        },
    );
    check(
        b"HIVMK:5:1:2+@3@+@\x80'",
        Hivmk1 {
            pending: b"+@\x80".to_vec(),
        },
    );
}

/// Rejects unframed data, missing required DEs and surplus DEs or groups.
#[test]
fn malformed_statement_bodies_are_not_fallback_layouts() {
    fn invalid<T: SegmentPayload<DecodeError = Error>>(wire: &[u8]) {
        assert!(matches!(
            parse(wire).decode_as::<T>(),
            Err(DecodeError::Payload(Error::Invalid(_)))
        ));
    }
    invalid::<Hikan6>(b"HIKAN:4:6:2'");
    invalid::<Hikan6>(b"HIKAN:4:6:2+@2@ok+ok'");
    for bytes in [
        b"HIKAZ:4:7:2++@2@ok'".as_slice(),
        b"HIKAZ:4:7:2+?@2?@ok'",
        b"HIKAZ:4:7:2+@2@ok:@1@x'",
        b"HIKAZ:4:7:2+@2@ok+@1@x:@1@y'",
        b"HIKAZ:4:7:2+@2@ok++@1@x'",
    ] {
        invalid::<Hikaz7>(bytes);
    }
    invalid::<Hivmk1>(b"HIVMK:4:1:2+@2@ok+@1@x'");
    invalid::<Hivmk1>(b"HIVMK:4:1+@2@ok'");
    let other_layout = parse(b"HIKAN:4:7:2+@2@ok'");
    assert!(matches!(
        other_layout.decode_as::<Hikan6>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(matches!(
        other_layout.decode_as::<Hikaz7>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(matches!(
        parse(b"HIKAZ:4:8+@2@ok'").decode_as::<Hikaz7>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(matches!(
        parse(b"HIKAN:4:8+@2@ok'").decode_as::<Hikan7>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(encode(&Hivmk1 { pending: vec![42] }, 0, None).is_err());
}
