//! Checks turnover parameter layouts against published and hand-built fixtures.

use finster::{
    business::{
        encode,
        settings::{Hikans6, Hikans7, Hikazs6, Hikazs7, TurnoverParameters},
    },
    field::job::{JobParameters, SecurityClass},
    parse_message,
    segments::{DecodeError, SegmentPayload},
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
        job: JobParameters::new(1, 2, SecurityClass::Authentication).expect("valid limits"),
        retention_days: 60,
        permits_entry_limit: true,
        permits_all_accounts: false,
    };
    let v7 = TurnoverParameters {
        job: JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation)
            .expect("valid limits"),
        retention_days: 9999,
        permits_entry_limit: false,
        permits_all_accounts: true,
    };
    /// Checks the concrete parameter body against its literal fixture.
    fn check<T>(bytes: &[u8], expected: T)
    where
        T: SegmentPayload + std::fmt::Debug + PartialEq,
    {
        let seg = parse(bytes);
        assert_eq!(seg.decode_as::<T>().expect("valid body"), expected);
        assert_eq!(
            encode(&expected, seg.seg_num(), seg.reference()).expect("valid settings"),
            bytes
        );
    }
    check(b"HIKANS:12:6:5+1+2+1+60:J:N'", Hikans6(common));
    check(
        b"HIKAZS:11:6:5+1+2+1+60:J:J'",
        Hikazs6(TurnoverParameters {
            permits_all_accounts: true,
            ..common
        }),
    );
    check(b"HIKANS:3:7:2+999+3+4+9999:N:J'", Hikans7(v7));
    check(
        b"HIKAZS:999:7:1+0+0+0+1:N:N'",
        Hikazs7(TurnoverParameters {
            job: JobParameters::new(0, 0, SecurityClass::NoService).expect("valid limits"),
            retention_days: 1,
            permits_entry_limit: false,
            permits_all_accounts: false,
        }),
    );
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
        assert!(
            matches!(seg.decode_as::<Hikazs6>(), Err(DecodeError::Payload(_))),
            "accepted {body}"
        );
    }
    let unsupported = parse(b"HIKANS:1:8+1+0+0+60:J:N'");
    assert!(matches!(
        unsupported.decode_as::<Hikans7>(),
        Err(DecodeError::WrongLayout { .. })
    ));
}

/// Rejects invalid values supplied directly to the outbound API.
#[test]
fn invalid_outbound_limits_and_header_are_rejected() {
    let valid = TurnoverParameters {
        job: JobParameters::new(1, 2, SecurityClass::Authentication).expect("valid limits"),
        retention_days: 1,
        permits_entry_limit: false,
        permits_all_accounts: true,
    };
    for retention_days in [0, 10000] {
        let invalid = TurnoverParameters {
            retention_days,
            ..valid
        };
        assert!(encode(&Hikans6(invalid), 1, Some(2)).is_err());
    }
    for (number, reference) in [
        (1, None),
        (0, Some(2)),
        (1000, Some(2)),
        (1, Some(0)),
        (1, Some(1000)),
    ] {
        assert!(encode(&Hikazs7(valid), number, reference).is_err());
    }
}
