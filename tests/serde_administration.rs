//! Checks derived segment bodies and their relationship to the segment header.

use finster::{
    administration::{
        envelope::{Hisyn4, Hnhbk3, SyncData},
        misc::Hksyn3,
    },
    parse_message,
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};
use serde::{Deserialize, Serialize};

/// Positional groups of distinct primitive types.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Primitives {
    /// Numeric group.
    number: u16,
    /// Boolean group.
    enabled: bool,
    /// Text group containing a reserved wire character.
    text: String,
}

/// Parses the single segment in a test fixture.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid segment syntax")
        .try_into()
        .expect("single segment");
    segment
}

/// Checks that derived fields retain their group boundaries and wire formats.
#[test]
fn primitive_struct_round_trip() {
    let value = Primitives {
        number: 42,
        enabled: true,
        text: "A+B".into(),
    };
    let body = to_body(&value).expect("encode primitives");
    assert_eq!(body, b"+42+J+A?+B");
    let wire = [b"HKTEST:1:1".as_slice(), &body, b"'"].concat();
    assert_eq!(from_body::<Primitives>(&parsed(&wire)), Ok(value));
}

/// Encodes and decodes each defined synchronization mode.
#[test]
fn synchronization_modes() {
    for (mode, literal) in [
        (0, b"HKSYN:5:3+0'"),
        (1, b"HKSYN:5:3+1'"),
        (2, b"HKSYN:5:3+2'"),
    ] {
        let value = Hksyn3 { mode };
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .write_payload(5, None, &value)
            .expect("synchronization request");
        assert_eq!(&bytes, literal);
        assert_eq!(
            parsed(literal).decode_as::<Hksyn3>().expect("valid mode"),
            value
        );
    }
}

/// Reads identical synchronization data under distinct real header bindings.
#[test]
fn synchronization_provenance_is_not_part_of_the_body() {
    for (wire, number, reference) in [
        (b"HISYN:7:4:2++3'".as_slice(), 7, 2),
        (b"HISYN:9:4:6++3'".as_slice(), 9, 6),
    ] {
        let segment = parsed(wire);
        let reply = segment.decode_as::<Hisyn4>().expect("bound reply");
        assert_eq!((reply.segment_number, reply.reference), (number, reference));
        assert_eq!(to_body(&reply).expect("body without binding"), b"++3");
        let mut output = Vec::new();
        let mut msg = MessageWriter::new(&mut output);
        assert!(
            msg.write_payload(number + 1, Some(reference), &reply)
                .is_err()
        );
        assert!(
            msg.write_payload(number, Some(reference + 1), &reply)
                .is_err()
        );
        msg.write_payload(number, Some(reference), &reply)
            .expect("consistent header");
        assert_eq!(output, wire);
    }
    let unbound = parsed(b"HISYN:7:4++3'");
    assert_eq!(
        from_body::<SyncData>(&unbound),
        Ok(SyncData::MessageNumber(3))
    );
    assert!(from_body::<Hisyn4>(&unbound).is_err());
    assert!(unbound.decode_as::<Hisyn4>().is_err());
}

/// Includes quoting in the advertised length of a reply.
#[test]
fn measured_reply_accounts_for_quoted_identifiers() {
    let reply = Hnhbk3::reply("A+B", 7, 17, "C:D", 7).expect("measured header");
    let mut bytes = Vec::new();
    reply
        .write_to(&mut MessageWriter::new(&mut bytes))
        .expect("reply header");
    assert_eq!(reply.inner.message_size, bytes.len() as u64 + 17);
    assert_eq!(
        parsed(&bytes)
            .decode_as::<Hnhbk3>()
            .expect("measured reply"),
        reply.inner
    );
}

/// Rejects a representable number outside the mode domain in both directions.
#[test]
fn invalid_synchronization_mode() {
    assert!(to_body(&Hksyn3 { mode: 3 }).is_err());
    assert!(from_body::<Hksyn3>(&parsed(b"HKSYN:5:3+3'")).is_err());
}

/// Keeps type, version and reference policy outside the derived body codec.
#[test]
fn header_validation_belongs_to_the_caller() {
    for wire in [
        b"HKEND:5:3+1'".as_slice(),
        b"HKSYN:5:2+1'",
        b"HKSYN:5:3:4+1'",
    ] {
        let segment = parsed(wire);
        assert!(segment.decode_as::<Hksyn3>().is_err());
        assert_eq!(from_body::<Hksyn3>(&segment), Ok(Hksyn3 { mode: 1 }));
    }
}
