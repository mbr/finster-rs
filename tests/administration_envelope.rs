//! Single-segment fixtures for Formals B.5.2, B.5.3 and C.8.2.2.

use finster::{
    administration::envelope::{EnvelopeError, Hisyn4, Hnhbk3, Hnhbs1, MessageReference, SyncData},
    parse_message,
    segments::{Segment, SegmentPayload},
    serde::ser::to_body,
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses a fixture without constructing it through the typed codec.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("valid wire fixture")
        .pop()
        .expect("fixture segment")
}

/// Checks a complete message boundary in both directions.
fn boundary<T>(wire: &[u8], number: u16, value: T)
where
    T: SegmentPayload<DecodeError = EnvelopeError>
        + serde::de::DeserializeOwned
        + serde::Serialize
        + std::fmt::Debug
        + PartialEq,
{
    assert_eq!(
        segment(wire).decode_as::<T>().expect("valid typed segment"),
        value
    );
    assert_eq!(
        segment(wire)
            .decode_serde_as::<T>()
            .expect("valid serde boundary"),
        value
    );
    let body = to_body(&value).expect("encode serde boundary");
    assert_eq!(
        body,
        wire[wire.iter().position(|&b| b == b'+').expect("body")..wire.len() - 1]
    );
    let mut bytes = Vec::new();
    Segment::new(number, value)
        .write_to(&mut MessageWriter::new(&mut bytes))
        .expect("valid message boundary");
    assert_eq!(bytes, wire);
}

#[test]
fn header_and_trailer_fixtures() {
    boundary(
        b"HNHBK:1:3+000000000323+300+0+1'",
        1,
        Hnhbk3 {
            message_size: 323,
            dialog_id: "0".into(),
            message_number: 1,
            reference: None,
        },
    );
    boundary(
        b"HNHBK:1:3+000000000319+300+4711+3+4711:3'",
        1,
        Hnhbk3 {
            message_size: 319,
            dialog_id: "4711".into(),
            message_number: 3,
            reference: Some(MessageReference {
                dialog_id: "4711".into(),
                message_number: 3,
            }),
        },
    );
    boundary(b"HNHBS:5:1+3'", 5, Hnhbs1 { message_number: 3 });
}

#[test]
fn distinct_sync_modes_preserve_field_positions() {
    for (wire, data) in [
        (
            &b"HISYN:10:4:8+Gr\xfc?+n'"[..],
            SyncData::SystemId("Gr\u{fc}+n".into()),
        ),
        (b"HISYN:10:4:8++9999'", SyncData::MessageNumber(9999)),
        (
            b"HISYN:10:4:8+++0'",
            SyncData::SecurityReferences {
                signing: 0,
                digital: None,
            },
        ),
        (
            b"HISYN:10:4:8+++9999999999999999+23'",
            SyncData::SecurityReferences {
                signing: 9_999_999_999_999_999,
                digital: Some(23),
            },
        ),
    ] {
        let reply = Hisyn4 {
            segment_number: 10,
            reference: 8,
            data,
        };
        assert_eq!(
            segment(wire)
                .decode_as::<Hisyn4>()
                .expect("valid synchronization reply"),
            reply
        );
        assert_eq!(
            segment(wire)
                .decode_serde_as::<Hisyn4>()
                .expect("header-bound reply"),
            reply
        );
        assert_eq!(
            to_body(&reply).expect("encode serde reply"),
            &wire[b"HISYN:10:4:8".len()..wire.len() - 1]
        );
        let mut bytes = Vec::new();
        reply
            .write_to(&mut MessageWriter::new(&mut bytes))
            .expect("write synchronization reply");
        assert_eq!(bytes, wire);
    }
}

#[test]
fn rejects_wrong_version_reference_shape_and_lexical_formats() {
    for wire in [
        &b"HNHBK:2:3+000000000100+300+0+1'"[..],
        b"HNHBK:1:3:1+000000000100+300+0+1'",
        b"HNHBK:1:3+100+300+0+1'",
        b"HNHBK:1:3+000000000100+310+0+1'",
        b"HNHBK:1:3+000000000100+300+@1@0+1'",
        b"HNHBK:1:3+000000000100+300++1'",
        b"HNHBK:1:3+000000000100+300+0+01'",
        b"HNHBK:1:3+000000000100+300+0+1+4711'",
        b"HNHBK:1:3+000000000100+300+0+1+4711:1:2'",
        b"HNHBK:1:3+000000000100+300+0+1+4711:1+extra'",
    ] {
        assert!(segment(wire).decode_serde_as::<Hnhbk3>().is_err());
        assert!(segment(wire).decode_as::<Hnhbk3>().is_err(), "{wire:?}");
    }
    for wire in [
        &b"HNHBS:2:2+1'"[..],
        b"HNHBS:2:1:1+1'",
        b"HNHBS:2:1+0'",
        b"HNHBS:2:1+10000'",
        b"HNHBS:2:1+1:2'",
        b"HNHBS:2:1+1+'",
    ] {
        assert!(segment(wire).decode_serde_as::<Hnhbs1>().is_err());
        assert!(segment(wire).decode_as::<Hnhbs1>().is_err(), "{wire:?}");
    }
    for wire in [
        &b"HISYN:3:3:8+id'"[..],
        b"HISYN:3:4+id'",
        b"HISYN:3:4:8+'",
        b"HISYN:3:4:8+id+1'",
        b"HISYN:3:4:8++++2'",
        b"HISYN:3:4:8+@2@id'",
        b"HISYN:3:4:8+id:extra'",
        b"HISYN:3:4:8++01'",
        b"HISYN:3:4:8+++10000000000000000'",
        b"HISYN:3:4:8+++1+-1'",
        b"HISYN:3:4:8+++1+2+'",
    ] {
        assert!(segment(wire).decode_serde_as::<Hisyn4>().is_err());
        assert!(segment(wire).decode_as::<Hisyn4>().is_err(), "{wire:?}");
    }
}

#[test]
fn unrepresentable_values_do_not_append_partial_segments() {
    let mut out = b"prefix".to_vec();
    let mut msg = MessageWriter::new(&mut out);
    let mut header = Segment::new(
        1,
        Hnhbk3 {
            message_size: 1_000_000_000_000,
            dialog_id: "ok".into(),
            message_number: 1,
            reference: None,
        },
    );
    assert!(header.write_to(&mut msg).is_err());
    header.inner.message_size = 100;
    header.inner.reference = Some(MessageReference {
        dialog_id: "bad\nID".into(),
        message_number: 1,
    });
    assert!(header.write_to(&mut msg).is_err());
    assert!(
        Segment::new(2, Hnhbs1 { message_number: 0 })
            .write_to(&mut msg)
            .is_err()
    );
    for data in [
        SyncData::SystemId("x".repeat(31)),
        SyncData::MessageNumber(10000),
        SyncData::SecurityReferences {
            signing: 1,
            digital: Some(10_000_000_000_000_000),
        },
    ] {
        assert!(
            Hisyn4 {
                segment_number: 3,
                reference: 2,
                data
            }
            .write_to(&mut msg)
            .is_err()
        );
    }
    assert_eq!(out, b"prefix");
}
