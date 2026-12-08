//! Independent wire fixtures for the FinTS 3.0 statement-response tables.

use finster::{
    business::{
        Error,
        binary::{Binary, LAYOUTS, Statements},
    },
    parse_message,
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

/// Builds the expected decoded fields independently of the wire grammar.
fn statements(version: u16, booked: &[u8], pending: Option<&[u8]>) -> Statements {
    Statements {
        version,
        booked: booked.to_vec(),
        pending: pending.map(<[u8]>::to_vec),
    }
}

/// Checks the layouts from the bank-response tables in C.2.1.1.1, .2 and .5.
#[test]
fn statement_responses_match_literal_wire_in_both_directions() {
    let cases: &[(&[u8], Binary)] = &[
        (
            b"HIKAZ:5:6:2+@7@\x00\xff@'?:+'",
            Binary::Hikaz(statements(6, b"\x00\xff@'?:+", None)),
        ),
        (
            b"HIKAZ:5:7:2+@8@:20:TEST+@4@\r\n:+'",
            Binary::Hikaz(statements(7, b":20:TEST", Some(b"\r\n:+"))),
        ),
        (
            b"HIKAN:5:6:2+@1@A+@0@'",
            Binary::Hikan(statements(6, b"A", Some(b""))),
        ),
        (
            b"HIKAN:5:7:2+@2@?:'",
            Binary::Hikan(statements(7, b"?:", None)),
        ),
        (b"HIVMK:5:1:2+@3@+@\x80'", Binary::Hivmk(b"+@\x80".to_vec())),
    ];
    let mut verified = Vec::new();
    for (wire, expected) in cases {
        let seg = parse(wire);
        assert_eq!(&Binary::decode(&seg).expect("valid response"), expected);
        assert_eq!(
            expected
                .encode(5, seg.reference())
                .expect("encode response"),
            *wire
        );
        verified.push((seg.seg_type().to_owned(), seg.version()));
    }
    assert_eq!(verified.len(), LAYOUTS.len());
    for &(kind, version) in LAYOUTS {
        assert!(verified.contains(&(kind.to_owned(), version)));
    }
}

/// Rejects unframed data, missing required DEs and surplus DEs or groups.
#[test]
fn malformed_statement_bodies_are_not_fallback_layouts() {
    for bytes in [
        b"HIKAN:4:6:2'".as_slice(),
        b"HIKAZ:4:7:2++@2@ok'",
        b"HIKAZ:4:7:2+?@2?@ok'",
        b"HIKAN:4:6:2+@2@ok+ok'",
        b"HIKAZ:4:7:2+@2@ok:@1@x'",
        b"HIKAZ:4:7:2+@2@ok+@1@x:@1@y'",
        b"HIKAZ:4:7:2+@2@ok++@1@x'",
        b"HIVMK:4:1:2+@2@ok+@1@x'",
        b"HIVMK:4:1+@2@ok'",
    ] {
        assert!(matches!(
            Binary::decode(&parse(bytes)),
            Err(Error::Invalid(_))
        ));
    }
    for bytes in [b"HIKAZ:4:8+@2@ok'".as_slice(), b"HIKANS:4:7+@2@ok'"] {
        assert!(matches!(
            Binary::decode(&parse(bytes)),
            Err(Error::Unsupported)
        ));
    }
    let unverified = Binary::Hikan(statements(8, b"x", None));
    assert!(matches!(
        unverified.encode(4, None),
        Err(Error::Unsupported)
    ));
    assert!(matches!(
        Binary::Hivmk(vec![42]).encode(0, None),
        Err(Error::Invalid(_))
    ));
}
