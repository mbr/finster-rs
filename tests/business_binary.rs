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
    serde::{de::from_body, ser::to_body},
    wire::ParsedSegment,
};
use serde::{Serialize, de::DeserializeOwned};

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
    fn check<T>(wire: &[u8], expected: T)
    where
        T: SegmentPayload<DecodeError = Error> + Debug + PartialEq + DeserializeOwned + Serialize,
    {
        let seg = parse(wire);
        assert_eq!(seg.decode_as::<T>().expect("valid response"), expected);
        let legacy = encode(&expected, 5, seg.reference()).expect("encode response");
        assert_eq!(legacy, wire);
        let start = legacy.iter().position(|&b| b == b'+').expect("body group");
        assert_eq!(
            to_body(&expected).expect("serialize response"),
            &legacy[start..legacy.len() - 1]
        );
        assert_eq!(
            from_body::<T>(&seg).expect("deserialize response"),
            expected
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
    fn invalid<T: SegmentPayload<DecodeError = Error> + DeserializeOwned>(wire: &[u8]) {
        assert!(from_body::<T>(&parse(wire)).is_err());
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
    assert!(matches!(
        parse(b"HIVMK:4:1+@2@ok'").decode_as::<Hivmk1>(),
        Err(DecodeError::Payload(Error::Invalid(_)))
    ));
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
