//! Checks turnover parameter layouts against published and hand-built fixtures.

use finster::{
    business::{
        Error,
        settings::{LAYOUTS, Settings, TurnoverParameters},
    },
    parse_message,
    wire::ParsedSegment,
};

/// Parses a single fixture while retaining its binary framing information.
fn parse(bytes: &[u8]) -> ParsedSegment {
    let mut segments = parse_message(bytes).expect("valid fixture syntax");
    assert_eq!(segments.len(), 1);
    segments.pop().expect("one segment")
}

/// Uses the two v6 Formals examples (Kontoumsätze Parameter), and independent
/// v7 examples following Messages C.2.1.1.1.2 and C.2.1.1.2.2.
#[test]
fn turnover_layouts_decode_and_write_exact_fields() {
    let common = TurnoverParameters {
        max_orders: 1,
        min_signatures: 2,
        security_class: 1,
        retention_days: 60,
        permits_entry_limit: true,
        permits_all_accounts: false,
    };
    let v7 = TurnoverParameters {
        max_orders: 999,
        min_signatures: 3,
        security_class: 4,
        retention_days: 9999,
        permits_entry_limit: false,
        permits_all_accounts: true,
    };
    let fixtures: &[(&[u8], Settings)] = &[
        (
            b"HIKANS:12:6:5+1+2+1+60:J:N'",
            Settings::NewEntries6(common),
        ),
        (
            b"HIKAZS:11:6:5+1+2+1+60:J:J'",
            Settings::DateRange6(TurnoverParameters {
                permits_all_accounts: true,
                ..common
            }),
        ),
        (b"HIKANS:3:7:2+999+3+4+9999:N:J'", Settings::NewEntries7(v7)),
        (
            b"HIKAZS:999:7:1+0+0+0+1:N:N'",
            Settings::DateRange7(TurnoverParameters {
                max_orders: 0,
                min_signatures: 0,
                security_class: 0,
                retention_days: 1,
                permits_entry_limit: false,
                permits_all_accounts: false,
            }),
        ),
    ];
    for (bytes, expected) in fixtures {
        let seg = parse(bytes);
        assert!(LAYOUTS.contains(&(seg.seg_type(), seg.version())));
        assert_eq!(Settings::decode(&seg).expect("valid body"), *expected);
        let mut actual = Vec::new();
        expected
            .encode(seg.seg_num(), seg.reference())
            .expect("valid settings")
            .write(&mut actual);
        assert_eq!(&actual, bytes);
    }
}

/// Rejects malformed scalar groups, invalid nested fields and extra positions.
#[test]
fn malformed_settings_are_not_accepted_as_partial_parameters() {
    for body in [
        "1+0+0+60:J",
        "1+0+0+60:J:N:",
        "1+0+0+60+J+N",
        "1+0+0+60:J:N+",
        "1:+0+0+60:J:N",
        "1+0+0+0:J:N",
        "01+0+0+60:J:N",
        "1+4+0+60:J:N",
        "1+0+5+60:J:N",
        "1+0+0+10000:J:N",
        "1+0+0+60::N",
        "1+0+0+60:Y:N",
        "1+0+0+60:J:@1@N",
    ] {
        let seg = parse(format!("HIKAZS:1:6:2+{body}'").as_bytes());
        assert!(Settings::decode(&seg).is_err(), "accepted {body}");
    }
    let unsupported = parse(b"HIKANS:1:8+1+0+0+60:J:N'");
    assert!(matches!(
        Settings::decode(&unsupported),
        Err(Error::Unsupported)
    ));
}

/// Rejects invalid values supplied directly to the outbound API.
#[test]
fn invalid_outbound_limits_and_header_are_rejected() {
    let valid = TurnoverParameters {
        max_orders: 1,
        min_signatures: 2,
        security_class: 1,
        retention_days: 1,
        permits_entry_limit: false,
        permits_all_accounts: true,
    };
    for invalid in [
        TurnoverParameters {
            max_orders: 1000,
            ..valid
        },
        TurnoverParameters {
            min_signatures: 4,
            ..valid
        },
        TurnoverParameters {
            security_class: 5,
            ..valid
        },
        TurnoverParameters {
            retention_days: 0,
            ..valid
        },
    ] {
        assert!(Settings::NewEntries6(invalid).encode(1, Some(2)).is_err());
    }
    for (number, reference) in [
        (1, None),
        (0, Some(2)),
        (1000, Some(2)),
        (1, Some(0)),
        (1, Some(1000)),
    ] {
        assert!(
            Settings::DateRange7(valid)
                .encode(number, reference)
                .is_err()
        );
    }
}
