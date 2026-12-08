//! Offline wire fixtures transcribed from PIN/TAN E.1 and the method tables
//! on pages 166-171. No authentication data or live bank traffic is used.

use finster::{
    parse_message,
    security::{
        SecurityError,
        legacy_params::{LegacyParams, Methods, decode},
    },
    wire::writer::MessageWriter,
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

/// Parses through the wire layer to retain text/binary provenance.
fn read(wire: &str) -> Result<LegacyParams, SecurityError> {
    decode(&parse_message(wire.as_bytes()).expect("valid wire syntax")[0])
}

#[test]
fn archived_layouts_match_independent_wire_images() {
    for fixture in [V1, V2, V3, V4, V5] {
        let body = read(fixture).expect("valid schema");
        let LegacyParams::Hitans { methods, .. } = &body;
        match methods {
            Methods::V1 { signature, methods } => {
                assert_eq!(*signature, 2);
                assert!(methods[0].deferred);
                assert_eq!(methods[0].lists.active, None);
            }
            Methods::V2(m) => {
                assert_eq!(m[0].policy.dialog, 4);
                assert!(m[0].challenge.class);
                assert!(!m[0].challenge.amount);
            }
            Methods::V3(m) => {
                assert_eq!(m.len(), 2);
                assert_eq!(m[0].active_media, None);
                assert_eq!(m[1].base.id.function, 903);
                assert_eq!(m[1].initialization, 2);
            }
            Methods::V4(m) => {
                assert_eq!(m[0].zka.name, None);
                assert_eq!(m[0].display.return_label, "Enter: TAN");
                assert!(m[0].sms_account);
                assert_eq!(m[0].active_media, Some(9));
            }
            Methods::V5(m) => {
                assert_eq!(m[0].return_length, 2048);
                assert_eq!(m[0].sms_account, 1);
                assert_eq!(m[0].order_account, 2);
                assert!(!m[0].challenge_class);
            }
        }
        let mut bytes = Vec::new();
        body.write(&mut MessageWriter::new(&mut bytes), 7, Some(3))
            .expect("write");
        assert_eq!(bytes, fixture.as_bytes());
    }
}

#[test]
fn requires_segment_reference_in_both_directions() {
    for fixture in [V1, V2, V3, V4, V5] {
        for replacement in ["+", ":+"] {
            let missing = fixture.replacen(":3+", replacement, 1);
            assert!(matches!(
                read(&missing),
                Err(SecurityError::Field("segment reference"))
            ));
        }
        let body = read(fixture).expect("valid referenced segment");
        let mut bytes = b"prefix".to_vec();
        assert_eq!(
            body.write(&mut MessageWriter::new(&mut bytes), 7, None),
            Err(SecurityError::Field("segment reference"))
        );
        assert_eq!(bytes, b"prefix");
    }
}

#[test]
fn rejects_layout_confusion_framing_and_invalid_domains() {
    for wire in [
        V1.replace(":0:2:900", ":0:900"),
        V1.replace("::J:J'", "::N:J'"),
        V1.replace(":900:2:", ":900:1:"),
        V2.replace("+N:N:1:", "+N:N:0:"),
        V3.replace(":J:4:2:", ":J:3:2:"),
        V2.replace(":2:N:J:N'", ":1:N:J:N'"),
        V3.replace(":02:0'", ":2:0'"),
        V3.replace(":01:2::903", ":01:2:903"),
        V4.replace(":256::", ":257::"),
        V4.replace(":N:J:N:J:J:", ":N:1:N:J:J:"),
        V5.replace(":2048::", ":2049::"),
        V5.replace(":997:", ":998:"),
        V5.replace(":1:2:N:J:", ":1:1:N:J:"),
        V5.replace(":CHIP:", ":@4@CHIP:"),
        V1.replace(":256::", ":256:@0@:"),
        V1.replace("+1+1+0", "+01+1+0"),
        V2.replace("+N:N:1:", "+N:N:1+"),
        V5.replace(":00:2'", ":00:2:1:X'"),
        "HITANS:7:2:3+1+1+0+J:N:0'".into(),
    ] {
        assert!(
            matches!(read(&wire), Err(SecurityError::Field(_))),
            "{wire}"
        );
    }
    for wire in [V1.replace("HITANS", "HITAN"), V5.replace(":5:3+", ":6:3+")] {
        assert!(matches!(read(&wire), Err(SecurityError::Unsupported)));
    }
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
    let body = decode(&segment[0]).expect("optional empty");
    let LegacyParams::Hitans {
        methods: Methods::V5(m),
        ..
    } = &body
    else {
        panic!("wrong version")
    };
    assert_eq!(m[0].display.name, "\u{e4}");
    let mut bytes = Vec::new();
    body.write(&mut MessageWriter::new(&mut bytes), 7, Some(3))
        .expect("write");
    wire.remove(wire.len() - 2);
    assert_eq!(bytes, wire);
}

#[test]
fn enforces_record_count_and_writer_rollback() {
    let records = (900..=997)
        .map(|id| format!(":{id}:2:IDX:Index:6:1:TAN:6::N:N"))
        .collect::<String>();
    let prefix = "HITANS:7:1:3+1+1+0+J:N:0:0";
    assert!(read(&format!("{prefix}{records}'")).is_ok());
    assert!(
        read(&format!(
            "{prefix}{records}:900:2:IDX:Index:6:1:TAN:6::N:N'"
        ))
        .is_err()
    );
    let mut body = read(V5).expect("valid fixture");
    let LegacyParams::Hitans {
        methods: Methods::V5(m),
        ..
    } = &mut body
    else {
        panic!("wrong version")
    };
    m[0].active_media = Some(10);
    let mut bytes = b"prefix".to_vec();
    assert!(
        body.write(&mut MessageWriter::new(&mut bytes), 7, Some(3))
            .is_err()
    );
    assert_eq!(bytes, b"prefix");
}
