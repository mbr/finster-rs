//! Independent wire fixtures for Security PIN/TAN B.5.1c, B.5.2c and D.

use finster::{
    parse_message,
    security::{
        SecurityError,
        params::{Params, decode},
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
fn unpack(wire: &str) -> Result<Params, SecurityError> {
    let segments = parse_message(wire.as_bytes()).expect("well-framed fixture");
    decode(&segments[0])
}

/// Checks that encoding recreates the fixture, including reference and padding.
fn fixture(wire: &str) -> Params {
    let value = unpack(wire).expect("valid HITANS");
    let mut bytes = Vec::new();
    value
        .write(&mut MessageWriter::new(&mut bytes), 3, Some(2))
        .expect("write");
    assert_eq!(bytes, wire.as_bytes());
    value
}

/// Exercises the version 6 layout, including process 1 and escaped delimiters.
#[test]
fn v6_methods_and_restrictions() {
    let Params::V6(ad) = fixture(V6) else {
        panic!("version 6")
    };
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
        (":01:", ":1:"),
        ("Code:2048", "@4@Code:2048"),
        ("SMS:mobileTAN::Mobile", "SMS:mobileTAN:@0@:Mobile"),
    ] {
        assert!(unpack(&V6.replace(from, to)).is_err(), "{from} -> {to}");
    }
}

/// Exercises conditional fields of all three version 7 method families.
#[test]
fn v7_conditional_records() {
    let Params::V7(ad) = fixture(V7) else {
        panic!("version 7")
    };
    let polling = ad.methods[0].polling.as_ref().expect("polling");
    assert_eq!(
        (polling.limit, polling.initial_delay, polling.retry_delay),
        (0, 15, 3)
    );
    assert_eq!((polling.manual, polling.automated), (None, Some(true)));
    assert!(ad.methods[1].polling.is_none());
    assert!(ad.methods.iter().all(|m| m.input.is_none()));
    fixture(SINGLE);
    let last_poll = "HITANS:3:7:2+1+1+0+N:N:0:903:2:APP:Decoupled::Approve:::Status:80:N:4:N:0:0:N:N:00:0:N:1:999:0:0";
    for suffix in ["'", ":N'", ":J:N'"] {
        fixture(&format!("{last_poll}{suffix}"));
    }
    assert!(unpack(&V7.replace("N:0:901:2:", "N:1:901:1:")).is_err());
    for (from, to) in [
        ("Decoupled:", "DecoupledPush:"),
        ("DecoupledPush:", "Decoupled:"),
        ("Approve:::", "Approve:6:1:"),
        ("::0:15:3:", "::0::3:"),
        ("::0:15:3:", "::1000:15:3:"),
        ("3::J:", "3::Y:"),
        ("Push:::", "Push:@0@::"),
    ] {
        assert!(unpack(&V7.replace(from, to)).is_err(), "{from} -> {to}");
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
        assert!(unpack(&SINGLE.replace(from, to)).is_err(), "{from} -> {to}");
    }
}

/// Exercises the maximum repeated count and rejects a 99th record.
#[test]
fn repetition_limits() {
    let records = (900..=997)
        .map(|id| format!("{id}:2:ID:::Name:6:1:Label:80:N:4:N:0:0:N:N:00:0:N"))
        .collect::<Vec<_>>();
    let prefix = "HITANS:3:7:2+1+1+0+N:N:0:";
    fixture(&format!("{prefix}{}'", records.join(":::::::")));
    assert!(
        unpack(&format!(
            "{prefix}{}:::::::{}'",
            records.join(":::::::"),
            records[0]
        ))
        .is_err()
    );
    assert!(unpack("HITANS:3:7:2+1+1+0+N:N:0'").is_err());
}

/// Requires a reference to the `HKVVB` request in both codec directions.
#[test]
fn hkvvb_reference_is_required() {
    for wire in [V6, V7] {
        let without_reference = wire.replacen(":2+", "+", 1);
        assert!(matches!(
            unpack(&without_reference),
            Err(SecurityError::Field("segment reference"))
        ));
        let params = unpack(wire).expect("valid referenced segment");
        let mut bytes = b"prefix".to_vec();
        assert_eq!(
            params.write(&mut MessageWriter::new(&mut bytes), 3, None),
            Err(SecurityError::Field("segment reference"))
        );
        assert_eq!(bytes, b"prefix");
    }
}

/// Rejects invalid constructed parameters without touching earlier segments.
#[test]
fn write_is_atomic() {
    let Params::V7(mut ad) = unpack(V7).expect("valid fixture") else {
        panic!("version 7")
    };
    ad.methods[1].name = "invalid\nname".into();
    let mut bytes = b"prefix".to_vec();
    assert!(
        Params::V7(ad)
            .write(&mut MessageWriter::new(&mut bytes), 3, Some(2))
            .is_err()
    );
    assert_eq!(bytes, b"prefix");
}
