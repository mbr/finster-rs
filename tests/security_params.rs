//! Independent wire fixtures for Security PIN/TAN B.5.1c, B.5.2c and D.

use finster::{
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hitans6, Hitans7},
    },
    wire::writer::MessageWriter,
};

/// Two method records; the first has an omitted media count before the repeat.
const V6: &str = "HITANS:3:6:2+1+1+0+N:J:1:900:1:HHD_1:HHD:1.3.1:Reader:6:1:Code:2048:N:4:N:0:2:J:N:01:0:J::997:2:SMS:mobileTAN::Mobile?+TAN:8:2:SMS?:Code:1:J:3:J:2:0:N:J:00:2:N:9'";
/// Decoupled polling without manual confirmation, then push without polling.
const V7: &str = "HITANS:3:7:2+999+0+4+J:N:0:901:2:APP_1:Decoupled::Approve:::Check app:80:N:4:N:0:0:N:N:00:1:N::0:15:3::J:902:2:APP_2:DecoupledPush::Push:::Check phone:80:N:4:N:0:0:N:N:02:2:N'";
/// One ordinary method with all trailing optionals omitted.
const SINGLE: &str = "HITANS:3:7:2+1+1+1+N:N:0:900:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N'";

/// Passes each independent fixture through the real wire parser.
fn unpack<T: SegmentPayload>(wire: &str) -> Result<T, DecodeError> {
    parse_message(wire.as_bytes()).expect("well-framed fixture")[0].decode_as::<T>()
}

/// Exercises version 6 process, scheme and method restrictions.
#[test]
fn v6_methods_and_restrictions() {
    for (from, to) in [
        ("N:J:1:", "N:J:0:"),
        ("N:4:N", "N:1:N"),
        ("N:4:N", "N:4:J"),
        ("HHD:1.3.1", "HHD:"),
        ("mobileTAN", "Decoupled"),
        ("997:2", "900:2"),
        ("2048:", "2049:"),
        ("2048:", "0:"),
        ("N:J:1:", "Y:J:1:"),
        (":01:", ":1:"),
        ("SMS:mobileTAN::Mobile", "SMS:mobileTAN:@0@:Mobile"),
    ] {
        assert!(
            unpack::<Hitans6>(&V6.replace(from, to)).is_err(),
            "{from} -> {to}"
        );
    }
}

/// DKB advertises `Secoder_UC` alongside standard methods in both layouts.
#[test]
fn unknown_scheme_preserves_the_method_record() {
    let six = V6.replace("HHD:1.3.1", "Secoder_UC:1.0");
    let seven = SINGLE.replace("ID:::", "ID:Secoder_UC:1.0:");
    let v6 = unpack::<Hitans6>(&six).expect("mixed method list");
    let v7 = unpack::<Hitans7>(&seven).expect("unknown scheme");
    for method in [&v6.methods[0], &v7.methods[0]] {
        assert_eq!(method.scheme.as_deref(), Some("Secoder_UC"));
        assert_eq!(method.scheme_version.as_deref(), Some("1.0"));
    }
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    writer.write_payload(3, Some(2), &v6).expect("write v6");
    writer.write_payload(3, Some(2), &v7).expect("write v7");
    assert_eq!(bytes, format!("{six}{seven}").as_bytes());
    for invalid in [
        seven.replace("Secoder_UC", &"X".repeat(33)),
        seven.replace("Secoder_UC", "@1@x"),
        seven.replace("6:1:Label", "::Label"),
    ] {
        assert!(unpack::<Hitans7>(&invalid).is_err());
    }
}

/// Exercises conditional fields of all three version 7 method families.
#[test]
fn v7_conditional_records() {
    let ad = unpack::<Hitans7>(V7).expect("polling and push methods");
    let polling = ad.methods[0].polling.as_ref().expect("decoupled polling");
    assert_eq!((polling.manual, polling.automated), (None, Some(true)));
    assert!(ad.methods[1].polling.is_none());
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes)
        .write_payload(3, Some(2), &ad)
        .expect("write polling and push methods");
    assert_eq!(bytes, V7.as_bytes());
    let last_poll = "HITANS:3:7:2+1+1+0+N:N:0:903:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:999:0:0";
    for suffix in ["'", ":N'", ":J:N'"] {
        unpack::<Hitans7>(&format!("{last_poll}{suffix}")).expect("optional confirmation flags");
    }
    assert!(unpack::<Hitans7>(&V7.replace("N:0:901:2:", "N:1:901:1:")).is_err());
    for (from, to) in [
        ("Decoupled:", "DecoupledPush:"),
        ("DecoupledPush:", "Decoupled:"),
        ("Approve:::", "Approve:6:1:"),
        ("::0:15:3:", "::0::3:"),
        ("::0:15:3:", "::1000:15:3:"),
        ("3::J:", "3::Y:"),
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
        ("0:N'", "0'"),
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
    unpack::<Hitans7>(&format!("{prefix}{}'", records.join(":::::::"))).expect("98 methods");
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
        unpack::<Hitans7>(&V7.replacen(":2+", "+", 1)),
        Err(DecodeError::Payload(_))
    ));
}

/// Rejects missing references and invalid parameters without changing earlier segments.
#[test]
fn write_rejects_invalid_advertisements_atomically() {
    let mut six = unpack::<Hitans6>(V6).expect("valid fixture");
    let mut seven = unpack::<Hitans7>(V7).expect("valid fixture");
    let mut bytes = SINGLE.as_bytes().to_vec();
    let mut writer = MessageWriter::new(&mut bytes);
    assert!(writer.write_payload(4, None, &six).is_err());
    six.methods[0].scheme = Some("App".into());
    assert!(writer.write_payload(4, Some(2), &six).is_err());
    seven.methods[1].name = "invalid\nname".into();
    assert!(writer.write_payload(4, Some(2), &seven).is_err());
    assert_eq!(bytes, SINGLE.as_bytes());
}
