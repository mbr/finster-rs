//! Message boundaries and synchronization rules from Formals B.5 and C.8.

use finster::{
    field::administration::envelope::SyncData,
    parse_message,
    segments::{
        hi::Hisyn4,
        hn::{Hnhbk3, Hnhbs1},
    },
    serde::de::from_body,
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses the single segment in a wire fixture.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("valid wire fixture")
        .pop()
        .expect("fixture segment")
}

/// The size of a reply includes quoting in its reference to the request.
#[test]
fn measured_reply_accounts_for_quoted_reference() {
    let mut reply = Hnhbk3::reply("0", 7, 17, "C:D", 7).expect("measured header");
    let mut bytes = Vec::new();
    reply
        .write_to(&mut MessageWriter::new(&mut bytes))
        .expect("reply header");
    assert!(bytes.ends_with(b"+C?:D:7'"));
    assert_eq!(reply.inner.message_size, bytes.len() as u64 + 17);
    reply.inner.message_size = 1_000_000_000_000;
    assert!(reply.write_to(&mut MessageWriter::new(&mut bytes)).is_err());
}

/// The combination of present groups distinguishes the two numeric sync modes.
#[test]
fn synchronization_numbers_and_header_binding() {
    let reply = segment(b"HISYN:10:4:8++9999'")
        .decode_as::<Hisyn4>()
        .expect("message number");
    assert_eq!(reply.data, SyncData::MessageNumber(9999));
    assert_eq!((reply.segment_number, reply.reference), (10, 8));
    let mut out = b"prefix".to_vec();
    let mut writer = MessageWriter::new(&mut out);
    assert!(writer.write_payload(9, Some(8), &reply).is_err());
    assert!(writer.write_payload(10, Some(7), &reply).is_err());
    assert_eq!(out, b"prefix");

    let keys = segment(b"HISYN:3:4:2+++9999999999999999+23'")
        .decode_as::<Hisyn4>()
        .expect("signature counters");
    assert_eq!(
        keys.data,
        SyncData::SecurityReferences {
            signing: 9_999_999_999_999_999,
            digital: Some(23)
        }
    );
}

/// Enforces the envelope position, protocol marker and field widths.
#[test]
fn rejects_invalid_message_boundaries() {
    for wire in [
        b"HNHBK:2:3+000000000100+300+0+1'".as_slice(),
        b"HNHBK:1:3:1+000000000100+300+0+1'",
        b"HNHBK:1:3+100+300+0+1'",
        b"HNHBK:1:3+00000000010X+300+0+1'",
        b"HNHBK:1:3+000000000100+310+0+1'",
        b"HNHBK:1:3+000000000100+300+0+1+4711'",
    ] {
        assert!(segment(wire).decode_as::<Hnhbk3>().is_err(), "{wire:?}");
    }
    for wire in [
        b"HNHBS:2:1:1+1'".as_slice(),
        b"HNHBS:2:1+0'",
        b"HNHBS:2:1+10000'",
    ] {
        assert!(segment(wire).decode_as::<Hnhbs1>().is_err(), "{wire:?}");
    }
}

/// A referenced reply must carry the data of exactly one synchronization mode.
#[test]
fn rejects_unbound_or_inconsistent_sync_data() {
    let unbound = segment(b"HISYN:3:4+id'");
    assert!(from_body::<Hisyn4>(&unbound).is_err());
    for wire in [
        b"HISYN:3:4:8+'".as_slice(),
        b"HISYN:3:4:8+id+1'",
        b"HISYN:3:4:8++++2'",
        b"HISYN:3:4:8+++10000000000000000'",
    ] {
        assert!(segment(wire).decode_as::<Hisyn4>().is_err(), "{wire:?}");
    }
    let oversized = Hisyn4 {
        segment_number: 3,
        reference: 8,
        data: SyncData::SecurityReferences {
            signing: 1,
            digital: Some(10_000_000_000_000_000),
        },
    };
    assert!(
        oversized
            .write_to(&mut MessageWriter::new(&mut Vec::new()))
            .is_err()
    );
}
