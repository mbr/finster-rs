//! Offline wire fixtures transcribed from PIN/TAN E.1 and the method tables
//! on pages 166-171. No authentication data or live bank traffic is used.

use finster::{
    parse_message,
    security::legacy_params::{Hitans1, Hitans2, Hitans3, Hitans4, Hitans5},
    segments::{DecodeError, SegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// First archived layout with the bank signature code and an empty list count.
const V1: &str = "HITANS:7:1:3+1+1+0+J:N:0:2:900:2:INDEX:Index:6:1:TAN:256::J:J'";
/// Second layout with typed dialog and challenge fields.
const V2: &str = "HITANS:7:2:3+1+1+0+N:N:1:901:1:PAPER:Paper:8:2:Code:10:2:J:4:2:N:J:N'";
/// Repeated methods with empty media counts in the middle and at the end.
const V3: &str = "HITANS:7:3:3+1+1+0+N:N:2:902:2:LIST:List:8:1:Code:9::N:4:0:J:N:J:01:2::903:1:OTHER:Other:8:1:Input:8:1:J:4:2:N:J:N:02:0'";
/// Standard fields with a missing ZKA name and a positional version string.
const V4: &str =
    "HITANS:7:4:3+1+1+0+N:N:0:904:2:PHONE::1.0:Mobile:6:1:Enter?: TAN:256::N:4:0:N:J:N:J:J:01:1:9'";
/// New account requirement codes and the expanded maximum return size.
const V5: &str =
    "HITANS:7:5:3+1+1+0+N:N:2:997:2:CHIP:HHD:1.4:Chip:8:2:Code:2048::J:3:2:J:1:2:N:J:00:2'";

/// Parses a single fixture while retaining wire framing and provenance.
fn parse(wire: &str) -> ParsedSegment {
    parse_message(wire.as_bytes())
        .expect("valid wire syntax")
        .remove(0)
}

/// Decodes an independent archived method layout.
fn fixture<T: SegmentPayload>(wire: &str) -> T {
    parse(wire).decode_as::<T>().expect("valid archived layout")
}

#[test]
fn requires_referenced_hitans_header() {
    for wrong in [V1.replace("HITANS", "HITAN"), V1.replace(":7:1:", ":7:2:")] {
        assert!(matches!(
            parse(&wrong).decode_as::<Hitans1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
    rejects::<Hitans1>(&[V1.replace(":3+", "+"), V1.replace(":3+", ":+")]);
}

#[test]
fn repeated_methods_preserve_interior_media_slot() {
    let body = fixture::<Hitans3>(V3);
    assert_eq!(body.methods[1].base.id.function, 903);
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes)
        .write_payload(7, Some(3), &body)
        .expect("encode repeated methods");
    assert_eq!(bytes, V3.as_bytes());
}

/// Checks schema rejection after successful wire framing.
fn rejects<T: SegmentPayload>(wires: &[String]) {
    for wire in wires {
        assert!(
            matches!(parse(wire).decode_as::<T>(), Err(DecodeError::Payload(_))),
            "{wire}"
        );
    }
}

#[test]
fn rejects_layout_confusion_framing_and_invalid_domains() {
    rejects::<Hitans1>(&[
        V1.replace(":0:2:900", ":0:900"),
        V1.replace("::J:J'", "::N:J'"),
        V1.replace(":900:2:", ":900:1:"),
        V1.replace(":256::", ":256:@0@:"),
    ]);
    rejects::<Hitans2>(&[
        V2.replace("+N:N:1:", "+N:N:0:"),
        V2.replace(":2:N:J:N'", ":1:N:J:N'"),
        V2.replace("+N:N:1:", "+N:N:1+"),
        "HITANS:7:2:3+1+1+0+J:N:0'".into(),
    ]);
    rejects::<Hitans3>(&[
        V3.replace(":J:4:2:", ":J:3:2:"),
        V3.replace(":02:0'", ":2:0'"),
        V3.replace(":01:2::903", ":01:2:903"),
    ]);
    rejects::<Hitans4>(&[
        V4.replace(":256::", ":257::"),
        V4.replace(":N:J:N:J:J:", ":N:1:N:J:J:"),
    ]);
    rejects::<Hitans5>(&[
        V5.replace(":2048::", ":2049::"),
        V5.replace(":997:", ":998:"),
        V5.replace(":1:2:N:J:", ":1:1:N:J:"),
        V5.replace(":CHIP:", ":@4@CHIP:"),
        V5.replace(":00:2'", ":00:2:1:X'"),
    ]);
}

/// Checks that invalid advertisements leave prior segments intact.
fn rejects_value<T: SegmentPayload>(value: T) {
    let mut bytes = V1.as_bytes().to_vec();
    assert!(
        MessageWriter::new(&mut bytes)
            .write_payload(7, Some(3), &value)
            .is_err()
    );
    assert_eq!(bytes, V1.as_bytes());
}

#[test]
fn rejects_invalid_constructed_advertisements() {
    let mut first = fixture::<Hitans1>(V1);
    first.signature = 1;
    rejects_value(first);
    let mut second = fixture::<Hitans2>(V2);
    second.options.order_hash = 0;
    rejects_value(second);
    let mut third = fixture::<Hitans3>(V3);
    third.methods[1].initialization = 3;
    rejects_value(third);
    let mut fourth = fixture::<Hitans4>(V4);
    fourth.methods[0].zka.name = Some(" leading".into());
    rejects_value(fourth);
    let mut fifth = fixture::<Hitans5>(V5);
    fifth.methods[0].active_media = Some(10);
    rejects_value(fifth);
}

#[test]
fn enforces_record_count() {
    let records = (900..=997)
        .map(|id| format!(":{id}:2:IDX:Index:6:1:TAN:6::N:N"))
        .collect::<String>();
    let prefix = "HITANS:7:1:3+1+1+0+J:N:0:0";
    fixture::<Hitans1>(&format!("{prefix}{records}'"));
    rejects::<Hitans1>(&[format!("{prefix}{records}:900:2:IDX:Index:6:1:TAN:6::N:N'")]);
}
