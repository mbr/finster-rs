//! Checks turnover parameters against the published layout and its limits.

use finster::{
    field::{
        business::{encode, settings::TurnoverParameters},
        job::{JobParameters, SecurityClass},
    },
    parse_message,
    segments::{DecodeError, hi::Hikans6},
    wire::ParsedSegment,
};

/// Parses a single fixture while retaining its binary framing information.
fn parse(bytes: &[u8]) -> ParsedSegment {
    let [seg] = parse_message(bytes)
        .expect("valid fixture syntax")
        .try_into()
        .expect("one segment");
    seg
}

/// Uses the v6 Formals example (Kontoumsätze Parameter).
#[test]
fn turnover_parameters_match_formals_example() {
    let wire = b"HIKANS:12:6:5+1+2+1+60:J:N'";
    let expected = Hikans6(TurnoverParameters {
        job: JobParameters::new(1, 2, SecurityClass::Authentication).expect("valid limits"),
        retention_days: 60,
        permits_entry_limit: true,
        permits_all_accounts: false,
    });
    assert_eq!(
        parse(wire).decode_as::<Hikans6>().expect("settings"),
        expected
    );
    assert_eq!(
        encode(&expected, 12, Some(5)).expect("encode settings"),
        wire
    );
}

/// Rejects invalid job limits, retention bounds and an ungrouped settings DEG.
#[test]
fn malformed_settings_are_not_accepted_as_partial_parameters() {
    for body in [
        "1+4+0+60:J:N",
        "1+0+0+0:J:N",
        "1+0+0+10000:J:N",
        "1+0+0+60+J+N",
    ] {
        let seg = parse(format!("HIKANS:1:6:2+{body}'").as_bytes());
        assert!(
            matches!(seg.decode_as::<Hikans6>(), Err(DecodeError::Payload(_))),
            "accepted {body}"
        );
    }
}

/// Rejects out-of-range retention periods on encode.
#[test]
fn invalid_outbound_retention_is_rejected() {
    let mut settings = parse(b"HIKANS:12:6:5+1+2+1+60:J:N'")
        .decode_as::<Hikans6>()
        .expect("valid settings");
    for days in [0, 10000] {
        settings.0.retention_days = days;
        assert!(encode(&settings, 12, Some(5)).is_err());
    }
}
