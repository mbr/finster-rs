//! Checks parameter frames against literal FinTS bytes and typed values.

use std::fmt::Debug;

use finster::{
    extensions::vop::parameters::{Hivoos1, Hivpas1, Hivpps1, ReportDelivery},
    field::job::{JobParameters, SecurityClass},
    segments::{DecodeError, SegmentPayload},
    wire::writer::MessageWriter,
};

#[path = "extensions/fixture.rs"]
mod fixture;

/// Checks the same body under both permitted reference forms.
fn fixture<T: SegmentPayload + Debug + Eq>(value: T, body: &[u8]) {
    for reference in [None, Some(1)] {
        let header = format!(
            "{}:2:1{}",
            T::TYPE,
            if reference.is_some() { ":1" } else { "" }
        );
        let expected = [header.as_bytes(), body, b"'"].concat();
        let mut encoded = Vec::new();
        MessageWriter::new(&mut encoded)
            .write_payload(2, reference, &value)
            .expect("valid parameters");
        assert_eq!(encoded, expected);
        let parsed = fixture::parsed(&expected);
        assert_eq!(parsed.decode_as::<T>().expect("valid fixture"), value);
    }
}

/// Covers job limits, flags, both delivery modes and repeated escaped text.
#[test]
fn exact_parameter_fixtures() {
    let job =
        JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation).expect("valid job");
    fixture(Hivpas1 { job }, b"+999+3+4");
    fixture(
        Hivoos1 {
            job,
            structured_disclosure: false,
            payment_orders: vec!["HKCCM".into(), "X:\u{dc}".into()],
        },
        b"+999+3+4+N:HKCCM:X?:\xdc",
    );
    let job = JobParameters::new(0, 0, SecurityClass::NoService).expect("valid job");
    for (delivery, max_transactions, body) in [
        (
            ReportDelivery::Cumulative,
            0,
            b"+0+0+0+0:J:V:N:J:urn?:\xfc;?+??:HKCCM:HKIPM".as_slice(),
        ),
        (
            ReportDelivery::Incremental,
            9_999_999,
            b"+0+0+0+9999999:J:S:N:J:urn?:\xfc;?+??:HKCCM:HKIPM",
        ),
    ] {
        fixture(
            Hivpps1 {
                job,
                max_transactions,
                structured_disclosure: true,
                delivery,
                single_order_batches: false,
                allow_entry_count: true,
                report_formats: "urn:\u{fc};+?".into(),
                payment_orders: vec!["HKCCM".into(), "HKIPM".into()],
            },
            body,
        );
    }
}

/// Requires a payload error rather than accepting a different layout failure.
fn rejects<T: SegmentPayload>(body: &str) {
    let wire = format!("{}:2:1:1{body}'", T::TYPE);
    let segment = fixture::parsed(wire.as_bytes());
    assert!(
        matches!(segment.decode_as::<T>(), Err(DecodeError::Payload(_))),
        "{body}"
    );
}

/// Exercises prefix constraints in both fixed and variable body schemas.
#[test]
fn malformed_job_parameters_and_headers() {
    for prefix in [
        "+01+0+0",
        "+1000+0+0",
        "+1+4+0",
        "+1+0+5",
        "+1:2+0+0",
        "+@1@1+0+0",
        "+1+00+0",
        "+1+0+0 ",
    ] {
        rejects::<Hivpas1>(prefix);
        rejects::<Hivoos1>(&format!("{prefix}+N:HKCCM"));
    }
    rejects::<Hivpas1>("+1+0");
    rejects::<Hivpas1>("+1+0+0+");
    for wire in [b"HIVPAS:2:2+1+0+0'", b"HIVOOS:2:1+1+0+0'"] {
        let segment = fixture::parsed(wire);
        assert!(matches!(
            segment.decode_as::<Hivpas1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// Checks counts, text framing, repertoire, widths and scalar codes.
#[test]
fn malformed_parameter_groups() {
    for group in [
        "J",
        "N:HKCCM:",
        "N:HkCCM",
        "N:1CCM",
        "J:HKABCDE",
        "N:@5@HKCCM",
        "X:HKCCM",
        "N: HKCCM",
        "N:HKCCM ",
        "J:HK\rCC",
        "J:HKCCM+HKIPM",
    ] {
        rejects::<Hivoos1>(&format!("+1+0+0+{group}"));
    }
    for group in [
        "10000000:J:S:N:J:fmt:HKCCM",
        "00:J:S:N:J:fmt:HKCCM",
        "0:J:SV:N:J:fmt:HKCCM",
        "0:J:S:N:Y:fmt:HKCCM",
        "0:J:S:N:J:fmt; ;fmt:HKCCM",
        "0:J:S:N:J:@3@fmt:HKCCM",
        "0:J:S:N:J:fmt",
        "0:J:S:N:J:fmt :HKCCM",
    ] {
        rejects::<Hivpps1>(&format!("+1+0+0+{group}"));
    }
    rejects::<Hivpps1>(&format!("+1+0+0+0:J:S:N:J:{}:HKCCM", "a".repeat(1025)));
}

/// Checks validation on typed input, including normalization of report text.
#[test]
fn encode_parameter_validation() {
    let job = JobParameters::new(1, 0, SecurityClass::NoService).expect("valid job");
    let mut value = Hivpps1 {
        job,
        max_transactions: 1,
        structured_disclosure: false,
        delivery: ReportDelivery::Incremental,
        single_order_batches: true,
        allow_entry_count: false,
        report_formats: " fmt ".into(),
        payment_orders: vec!["HKCCM".into()],
    };
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes)
        .write_payload(2, None, &value)
        .expect("valid parameters");
    assert_eq!(bytes, b"HIVPPS:2:1+1+0+0+1:N:S:J:N:fmt:HKCCM'");
    for (limit, formats, orders) in [
        (10_000_000, "fmt", vec!["HKCCM"]),
        (1, "fmt;", vec!["HKCCM"]),
        (1, "fmt", vec![]),
        (1, "fmt", vec!["HKccm"]),
        (1, "fmt", vec!["HKCCM "]),
        (1, "\u{100}", vec!["HKCCM"]),
    ] {
        value.max_transactions = limit;
        value.report_formats = formats.into();
        value.payment_orders = orders.into_iter().map(String::from).collect();
        assert!(
            MessageWriter::new(&mut Vec::new())
                .write_payload(2, None, &value)
                .is_err()
        );
    }
}
