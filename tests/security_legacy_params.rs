//! Offline wire fixtures transcribed from PIN/TAN E.1 and the method tables
//! on pages 166-171. No authentication data or live bank traffic is used.

use finster::{
    parse_message,
    security::{
        SecurityError,
        legacy_params::{Hitans1, Hitans2, Hitans3, Hitans4, Hitans5},
    },
    segments::{DecodeError, SegmentPayload},
    serde::{de::from_body, ser::to_body},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};
use serde::{Serialize, de::DeserializeOwned};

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

/// Writes a parameter body under a referenced response header.
fn encode<T: SegmentPayload>(body: &T) -> Result<Vec<u8>, WriteError> {
    let mut bytes = Vec::new();
    body.write(
        &mut MessageWriter::new(&mut bytes)
            .segment_with_reference(T::TYPE, 7, T::VERSION, 3)
            .expect("valid header"),
    )?;
    Ok(bytes)
}

/// Checks that a layout accepts only its own referenced header and wire image.
fn fixture<T>(wire: &str) -> T
where
    T: SegmentPayload<DecodeError = SecurityError> + Serialize + DeserializeOwned + PartialEq,
{
    for wrong in [
        wire.replace("HITANS", "HITAN"),
        wire.replacen(&format!(":7:{}:", T::VERSION), ":7:6:", 1),
    ] {
        assert!(parse(&wrong).decode_serde_as::<T>().is_err());
        assert!(matches!(
            parse(&wrong).decode_as::<T>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
    for replacement in ["+", ":+"] {
        let missing = parse(&wire.replacen(":3+", replacement, 1));
        assert!(missing.decode_serde_as::<T>().is_err());
        assert!(matches!(
            missing.decode_as::<T>(),
            Err(DecodeError::Payload(SecurityError::Field(
                "segment reference"
            )))
        ));
    }
    let body = parse(wire).decode_as::<T>().expect("valid schema");
    let legacy = encode(&body).expect("valid body");
    assert_eq!(legacy, wire.as_bytes());
    let decoded = parse_message(&legacy).expect("legacy framing")[0]
        .decode_serde_as::<T>()
        .expect("Serde reads legacy output");
    assert!(decoded == body);
    let encoded = to_body(&decoded).expect("Serde writes advertisement");
    let header = format!("HITANS:7:{}:3", T::VERSION);
    let framed = [header.as_bytes(), encoded.as_slice(), b"'"].concat();
    assert_eq!(framed, legacy);
    assert!(
        parse_message(&framed).expect("Serde framing")[0]
            .decode_as::<T>()
            .expect("legacy reads Serde output")
            == decoded
    );
    body
}

#[test]
fn archived_layouts_match_independent_wire_images() {
    let first = fixture::<Hitans1>(V1);
    assert_eq!(first.signature, 2);
    assert!(first.methods[0].deferred);
    assert_eq!(first.methods[0].lists.active, None);

    let m = fixture::<Hitans2>(V2).methods;
    assert_eq!(m[0].policy.dialog, 4);
    assert!(m[0].challenge.class);
    assert!(!m[0].challenge.amount);

    let m = fixture::<Hitans3>(V3).methods;
    assert_eq!(m.len(), 2);
    assert_eq!(m[0].active_media, None);
    assert_eq!(m[1].base.id.function, 903);
    assert_eq!(m[1].initialization, 2);

    let m = fixture::<Hitans4>(V4).methods;
    assert_eq!(m[0].zka.name, None);
    assert_eq!(m[0].display.return_label, "Enter: TAN");
    assert!(m[0].sms_account);
    assert_eq!(m[0].active_media, Some(9));

    let m = fixture::<Hitans5>(V5).methods;
    assert_eq!(m[0].return_length, 2048);
    assert_eq!(m[0].sms_account, 1);
    assert_eq!(m[0].order_account, 2);
    assert!(!m[0].challenge_class);
}

/// Checks schema rejection after successful wire framing.
fn rejects<T: SegmentPayload<DecodeError = SecurityError> + DeserializeOwned>(wires: &[String]) {
    for wire in wires {
        assert!(from_body::<T>(&parse(wire)).is_err(), "{wire}");
        assert!(
            matches!(
                parse(wire).decode_as::<T>(),
                Err(DecodeError::Payload(SecurityError::Field(_)))
            ),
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
        V1.replace("+1+1+0", "+01+1+0"),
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

#[test]
fn canonicalizes_trailing_empty_without_losing_latin1() {
    let mut wire = V5
        .replace("Chip", "X")
        .replace("00:2'", "00:2:'")
        .into_bytes();
    let label = wire
        .iter()
        .position(|&b| b == b'X')
        .expect("label placeholder");
    wire[label] = 0xe4;
    let segment = parse_message(&wire).expect("wire");
    let body = segment[0].decode_as::<Hitans5>().expect("optional empty");
    let decoded: Hitans5 = from_body(&segment[0]).expect("Serde optional empty");
    assert!(body == decoded);
    assert_eq!(body.methods[0].display.name, "\u{e4}");
    wire.remove(wire.len() - 2);
    assert_eq!(encode(&body).expect("valid body"), wire);
    assert_eq!(
        to_body(&decoded).expect("Serde canonical body"),
        &wire[b"HITANS:7:5:3".len()..wire.len() - 1]
    );
}

/// Compares rejection of invalid constructed values without parsing wire bytes.
fn rejects_value<T: SegmentPayload + Serialize>(value: T) {
    assert!(encode(&value).is_err());
    assert!(to_body(&value).is_err());
}

#[test]
fn invalid_constructed_advertisements_fail_both_encoders() {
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
}

#[test]
fn enforces_record_count_and_rejects_invalid_writes() {
    let records = (900..=997)
        .map(|id| format!(":{id}:2:IDX:Index:6:1:TAN:6::N:N"))
        .collect::<String>();
    let prefix = "HITANS:7:1:3+1+1+0+J:N:0:0";
    fixture::<Hitans1>(&format!("{prefix}{records}'"));
    rejects::<Hitans1>(&[format!("{prefix}{records}:900:2:IDX:Index:6:1:TAN:6::N:N'")]);
    let mut body = parse(V5).decode_as::<Hitans5>().expect("valid fixture");
    body.methods[0].active_media = Some(10);
    assert!(to_body(&body).is_err());
    assert!(matches!(
        encode(&body),
        Err(WriteError::InvalidField("parameter number"))
    ));
}
