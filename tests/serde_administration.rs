//! Checks derived segment bodies against literal bytes and the legacy codec.

use finster::{
    administration::{
        NumberedPayload,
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

/// Compares body bytes and decoded values across both codecs for every mode.
#[test]
fn synchronization_body_parity() {
    for (mode, literal) in [(0, b"+0"), (1, b"+1"), (2, b"+2")] {
        let value = Hksyn3 { mode };
        let mut legacy = Vec::new();
        value
            .encode(&mut MessageWriter::new(&mut legacy), 5, None)
            .expect("legacy encode");
        let legacy_body = legacy
            .strip_prefix(b"HKSYN:5:3")
            .and_then(|tail| tail.strip_suffix(b"'"))
            .expect("legacy framing");
        let body = to_body(&value).expect("derived encode");
        assert_eq!(body, literal);
        assert_eq!(body, legacy_body);

        let segment = parsed(&legacy);
        assert_eq!(segment.decode_as::<Hksyn3>().expect("legacy decode"), value);
        assert_eq!(from_body::<Hksyn3>(&segment), Ok(value));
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
        let reply = segment.decode_serde_as::<Hisyn4>().expect("bound reply");
        assert_eq!((reply.segment_number, reply.reference), (number, reference));
        assert_eq!(reply, segment.decode_as::<Hisyn4>().expect("legacy reply"));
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
    assert!(unbound.decode_serde_as::<Hisyn4>().is_err());
}

/// Measures a quoted reply identifier against both body codecs.
#[test]
fn measured_reply_accounts_for_quoted_identifiers() {
    let reply = Hnhbk3::reply("A+B", 7, 17, "C:D", 7).expect("measured header");
    let mut legacy = Vec::new();
    reply
        .write_to(&mut MessageWriter::new(&mut legacy))
        .expect("legacy header");
    assert_eq!(reply.inner.message_size, legacy.len() as u64 + 17);
    assert_eq!(
        to_body(&reply.inner).expect("serde header"),
        &legacy[b"HNHBK:1:3".len()..legacy.len() - 1]
    );
    assert_eq!(
        parsed(&legacy)
            .decode_serde_as::<Hnhbk3>()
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
