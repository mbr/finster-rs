//! Independent wire fixtures for Security PIN/TAN B.5.1c, B.5.2c and D.

use finster::{
    parse_message,
    security::{
        SecurityError,
        params::{Hitans6, Hitans7},
    },
    segments::{DecodeError, SegmentPayload},
    serde::ser::to_body,
    wire::writer::MessageWriter,
};
use serde::{Serialize, de::DeserializeOwned};

/// Two method records; the first has an omitted media count before the repeat.
const V6: &str = "HITANS:3:6:2+1+1+0+N:J:1:900:1:HHD_1:HHD:1.3.1:Reader:6:1:Code:2048:N:4:N:0:2:J:N:01:0:J::997:2:SMS:mobileTAN::Mobile?+TAN:8:2:SMS?:Code:1:J:3:J:2:0:N:J:00:2:N:9'";
/// Decoupled polling without manual confirmation, then push without polling.
const V7: &str = "HITANS:3:7:2+999+0+4+J:N:0:901:2:APP_1:Decoupled::Approve:::Check app:80:N:4:N:0:0:N:N:00:1:N::0:15:3::J:902:2:APP_2:DecoupledPush::Push:::Check phone:80:N:4:N:0:0:N:N:02:2:N'";
/// One ordinary method with all trailing optionals omitted.
const SINGLE: &str = "HITANS:3:7:2+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'";

/// Passes each independent fixture through the real wire parser.
fn unpack<T: DeserializeOwned + SegmentPayload>(
    wire: &str,
) -> Result<T, DecodeError<T::DecodeError>> {
    let segments = parse_message(wire.as_bytes()).expect("well-framed fixture");
    let segment = &segments[0];
    let legacy = segment.decode_as::<T>();
    assert_eq!(
        legacy.is_ok(),
        segment.decode_serde_as::<T>().is_ok(),
        "acceptance differs: {wire}"
    );
    legacy
}

/// Checks that encoding recreates the fixture, including reference and padding.
fn fixture<T>(wire: &str) -> T
where
    T: DeserializeOwned
        + Serialize
        + SegmentPayload<DecodeError = SecurityError>
        + std::fmt::Debug
        + Eq,
{
    let parsed = parse_message(wire.as_bytes()).expect("well-framed fixture");
    let segment = &parsed[0];
    let value = segment.decode_as::<T>().expect("valid HITANS");
    let derived = segment.decode_serde_as::<T>().expect("valid Serde HITANS");
    assert_eq!(derived, value);
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    derived
        .write(
            &mut writer
                .segment_with_reference(
                    T::TYPE,
                    segment.seg_num(),
                    T::VERSION,
                    segment.reference().expect("bank reference"),
                )
                .expect("header"),
        )
        .expect("write");
    assert_eq!(bytes, wire.as_bytes());
    let legacy_wire = parse_message(&bytes).expect("legacy encoding");
    assert_eq!(
        legacy_wire[0]
            .decode_serde_as::<T>()
            .expect("Serde reads legacy encoding"),
        value
    );
    let (header, _) = wire.split_once('+').expect("fixture body");
    let body = to_body(&value).expect("Serde writes legacy value");
    let serde_wire = [header.as_bytes(), &body, b"'"].concat();
    assert_eq!(serde_wire, bytes);
    let parsed = parse_message(&serde_wire).expect("Serde encoding");
    assert_eq!(
        parsed[0]
            .decode_as::<T>()
            .expect("legacy reads Serde encoding"),
        derived
    );
    value
}

/// Exercises the version 6 layout, including process 1 and escaped delimiters.
#[test]
fn v6_methods_and_restrictions() {
    let ad = fixture::<Hitans6>(V6);
    assert_eq!(ad.methods.len(), 2);
    assert_eq!(ad.methods[0].scheme_version.as_deref(), Some("1.3.1"));
    assert_eq!(ad.methods[0].initialization, 1);
    assert_eq!(ad.methods[1].name, "Mobile+TAN");
    assert_eq!(ad.methods[1].return_label, "SMS:Code");
    assert_eq!(ad.methods[1].active_media, Some(9));
    for (from, to) in [
        ("N:J:1:", "N:J:0:"),
        ("N:4:N", "N:1:N"),
        ("N:4:N", "N:4:J"),
        ("HHD:1.3.1", "HHD:"),
        ("mobileTAN", "Decoupled"),
        ("997:2", "900:2"),
        ("2048:", "2049:"),
        ("2048:", "0:"),
        ("N:J:1:", "N:J:@1@1:"),
        ("N:J:1:", "Y:J:1:"),
        ("+1+1+0+", "+01+1+0+"),
        (":01:", ":1:"),
        ("Code:2048", "@4@Code:2048"),
        ("SMS:mobileTAN::Mobile", "SMS:mobileTAN:@0@:Mobile"),
    ] {
        assert!(
            unpack::<Hitans6>(&V6.replace(from, to)).is_err(),
            "{from} -> {to}"
        );
    }
}

/// Exercises conditional fields of all three version 7 method families.
#[test]
fn v7_conditional_records() {
    let ad = fixture::<Hitans7>(V7);
    let polling = ad.methods[0].polling.as_ref().expect("polling");
    assert_eq!(
        (polling.limit, polling.initial_delay, polling.retry_delay),
        (0, 15, 3)
    );
    assert_eq!((polling.manual, polling.automated), (None, Some(true)));
    assert!(ad.methods[1].polling.is_none());
    assert!(ad.methods.iter().all(|m| m.input.is_none()));
    fixture::<Hitans7>(SINGLE);
    let last_poll = "HITANS:3:7:2+1+1+0+N:N:0:903:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:999:0:0";
    for suffix in ["'", ":N'", ":J:N'"] {
        fixture::<Hitans7>(&format!("{last_poll}{suffix}"));
    }
    assert!(unpack::<Hitans7>(&V7.replace("N:0:901:2:", "N:1:901:1:")).is_err());
    for (from, to) in [
        ("Decoupled:", "DecoupledPush:"),
        ("DecoupledPush:", "Decoupled:"),
        ("Approve:::", "Approve:6:1:"),
        ("::0:15:3:", "::0::3:"),
        ("::0:15:3:", "::1000:15:3:"),
        ("3::J:", "3::Y:"),
        ("Push:::", "Push:@0@::"),
    ] {
        assert!(
            unpack::<Hitans7>(&V7.replace(from, to)).is_err(),
            "{from} -> {to}"
        );
    }
    for (from, to) in [
        ("6:1:Label", "::Label"),
        ("6:1:Label", "06:1:Label"),
        ("6:1:Label", "6:3:Label"),
        ("'", ":1:0'"),
        ("N:N:0:", "N:N:3:"),
        ("+1+1+1+", "+1+4+1+"),
        ("+1+1+1+", "+1+1+5+"),
        ("+1+1+1+", "+1:2+1+1+"),
        ("+1+1+1+", "+1+1+1+0+"),
        ("900:2", "998:2"),
        (":2:ID", ":3:ID"),
        ("Label:80", "Label:080"),
        ("0:N'", "0'"),
        ("HITANS", "HKTAN"),
        (":7:2+", ":5:2+"),
    ] {
        assert!(
            unpack::<Hitans7>(&SINGLE.replace(from, to)).is_err(),
            "{from} -> {to}"
        );
    }
}

/// Exercises the maximum repeated count and rejects a 99th record.
#[test]
fn repetition_limits() {
    let records = (900..=997)
        .map(|id| format!("{id}:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N"))
        .collect::<Vec<_>>();
    let prefix = "HITANS:3:7:2+1+1+0+N:N:0:";
    fixture::<Hitans7>(&format!("{prefix}{}'", records.join(":::::::")));
    assert!(
        unpack::<Hitans7>(&format!(
            "{prefix}{}:::::::{}'",
            records.join(":::::::"),
            records[0]
        ))
        .is_err()
    );
    assert!(unpack::<Hitans7>("HITANS:3:7:2+1+1+0+N:N:0'").is_err());
}

/// Requires the advertised layout and a reference to the `HKVVB` request.
#[test]
fn header_must_match() {
    assert!(matches!(
        unpack::<Hitans7>(V6),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(matches!(
        unpack::<Hitans6>(V7),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(unpack::<Hitans6>(&V6.replacen(":2+", "+", 1)).is_err());
    assert!(matches!(
        unpack::<Hitans7>(&V7.replacen(":2+", "+", 1)),
        Err(DecodeError::Payload(SecurityError::Field(
            "segment reference"
        )))
    ));
}

/// Rejects invalid constructed parameters before writing any body fields.
#[test]
fn write_validates_before_emitting_fields() {
    let mut six = unpack::<Hitans6>(V6).expect("valid fixture");
    six.methods[0].scheme = Some("App".into());
    assert!(to_body(&six).is_err());
    let mut buf = Vec::new();
    let mut writer = MessageWriter::new(&mut buf);
    assert!(
        six.write(
            &mut writer
                .segment_with_reference(Hitans6::TYPE, 3, Hitans6::VERSION, 2)
                .expect("valid header")
        )
        .is_err()
    );
    assert_eq!(buf, b"HITANS:3:6:2'");
    let mut ad = unpack::<Hitans7>(V7).expect("valid fixture");
    ad.methods[1].name = "invalid\nname".into();
    assert!(to_body(&ad).is_err());
    let mut bytes = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut bytes);
        let mut body = writer
            .segment_with_reference(Hitans7::TYPE, 3, Hitans7::VERSION, 2)
            .expect("valid bank header");
        assert!(ad.write(&mut body).is_err());
    }
    assert_eq!(bytes, b"HITANS:3:7:2'");
}
