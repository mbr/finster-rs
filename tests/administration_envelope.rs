//! Single-segment fixtures for Formals B.5.2, B.5.3 and C.8.2.2.

use finster::{
    administration::envelope::{
        EnvelopeError, MessageHeader, MessageReference, MessageTrailer, SyncData, SyncResponse,
    },
    parse_message,
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Parses a fixture without constructing it through the typed codec.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("valid wire fixture")
        .pop()
        .expect("fixture segment")
}

/// Compares both codec directions against independent wire and typed values.
fn fixture<T>(
    wire: &[u8],
    value: T,
    write: fn(&T, &mut MessageWriter<'_>) -> Result<(), WriteError>,
) where
    T: for<'a> TryFrom<&'a ParsedSegment, Error = EnvelopeError> + std::fmt::Debug + PartialEq,
{
    assert_eq!(
        T::try_from(&segment(wire)).expect("valid typed segment"),
        value
    );
    let mut bytes = Vec::new();
    write(&value, &mut MessageWriter::new(&mut bytes)).expect("valid typed value");
    assert_eq!(bytes, wire);
}

#[test]
fn header_and_trailer_fixtures() {
    fixture(
        b"HNHBK:1:3+000000000323+300+0+1'",
        MessageHeader {
            message_size: 323,
            dialog_id: "0".into(),
            message_number: 1,
            reference: None,
        },
        MessageHeader::write_to,
    );
    fixture(
        b"HNHBK:1:3+000000000319+300+4711+3+4711:3'",
        MessageHeader {
            message_size: 319,
            dialog_id: "4711".into(),
            message_number: 3,
            reference: Some(MessageReference {
                dialog_id: "4711".into(),
                message_number: 3,
            }),
        },
        MessageHeader::write_to,
    );
    fixture(
        b"HNHBS:5:1+3'",
        MessageTrailer {
            segment_number: 5,
            message_number: 3,
        },
        MessageTrailer::write_to,
    );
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
        fixture(
            wire,
            SyncResponse {
                segment_number: 10,
                reference: 8,
                data,
            },
            SyncResponse::write_to,
        );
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
        assert!(MessageHeader::try_from(&segment(wire)).is_err(), "{wire:?}");
    }
    for wire in [
        &b"HNHBS:2:2+1'"[..],
        b"HNHBS:2:1:1+1'",
        b"HNHBS:2:1+0'",
        b"HNHBS:2:1+10000'",
        b"HNHBS:2:1+1:2'",
        b"HNHBS:2:1+1+'",
    ] {
        assert!(
            MessageTrailer::try_from(&segment(wire)).is_err(),
            "{wire:?}"
        );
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
        assert!(SyncResponse::try_from(&segment(wire)).is_err(), "{wire:?}");
    }
}

#[test]
fn unrepresentable_values_do_not_append_partial_segments() {
    let mut out = b"prefix".to_vec();
    let mut msg = MessageWriter::new(&mut out);
    let mut header = MessageHeader {
        message_size: 1_000_000_000_000,
        dialog_id: "ok".into(),
        message_number: 1,
        reference: None,
    };
    assert!(header.write_to(&mut msg).is_err());
    header.message_size = 100;
    header.reference = Some(MessageReference {
        dialog_id: "bad\nID".into(),
        message_number: 1,
    });
    assert!(header.write_to(&mut msg).is_err());
    assert!(
        MessageTrailer {
            segment_number: 2,
            message_number: 0
        }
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
            SyncResponse {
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
