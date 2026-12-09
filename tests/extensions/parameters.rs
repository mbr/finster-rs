//! Exercises parameters payloads against original VOP fixtures.

use std::fmt::Debug;

use finster::{
    extensions::vop::parameters::{Hivoos1, Hivpas1, Hivpps1, ReportDelivery},
    field::job::{JobParameters, SecurityClass},
    segments::SegmentPayload,
    wire::writer::{MessageWriter, WriteError},
};

use super::fixture::parsed;

/// Compares the typed payload and its wire image independently.
fn fixture<T: SegmentPayload<DecodeError = WriteError> + Debug + Eq>(value: T, wire: &[u8]) {
    assert_eq!(parsed(wire).decode_as::<T>().expect("valid fixture"), value);
    let mut bytes = Vec::new();
    value
        .write(
            &mut MessageWriter::new(&mut bytes)
                .segment_with_reference(T::TYPE, 2, T::VERSION, 1)
                .expect("valid header"),
        )
        .expect("valid parameters");
    assert_eq!(bytes, wire);
}

/// Checks scalar prefixes, escaped URNs and repeated fields within a DEG.
#[test]
fn parameter_fixtures() {
    let job =
        JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation).expect("valid limits");
    fixture(Hivpas1 { job }, b"HIVPAS:2:1:1+999+3+4'");
    fixture(
        Hivoos1 {
            job,
            structured_disclosure: false,
            payment_orders: vec!["HKCCM".into(), "HKIPM".into()],
        },
        b"HIVOOS:2:1:1+999+3+4+N:HKCCM:HKIPM'",
    );
    fixture(
        Hivpps1 {
            job,
            max_transactions: 0,
            structured_disclosure: true,
            delivery: ReportDelivery::Cumulative,
            single_order_batches: false,
            allow_entry_count: true,
            report_formats: "urn:pain.002;urn:pain.002.001.10".into(),
            payment_orders: vec!["HKCCS".into(), "HKCCM".into()],
        },
        b"HIVPPS:2:1:1+999+3+4+0:J:V:N:J:urn?:pain.002;urn?:pain.002.001.10:HKCCS:HKCCM'",
    );
}

/// Rejects invalid codes, framing, counts, lengths and group boundaries.
#[test]
fn malformed_parameters() {
    for fields in [
        "10000000:J:S:J:N:fmt:HKCCS",
        "00:J:S:J:N:fmt:HKCCS",
        "1:J:X:J:N:fmt:HKCCS",
        "1:J:S:N:Y:fmt:HKCCS",
        "1:J:S:N:N::HKCCS",
        "1:J:S:N:N:fmt;;fmt:HKCCS",
        "1:J:S:N:N:fmt",
        "1:J:S:N:N:fmt:HKCCS+HKCCM",
    ] {
        assert!(
            parsed(format!("HIVPPS:2:1:1+1+0+0+{fields}'").as_bytes())
                .decode_as::<Hivpps1>()
                .is_err(),
            "{fields}"
        );
    }
    let long = format!("HIVPPS:2:1:1+1+0+0+1:N:S:N:N:{}:HKCCS'", "x".repeat(1025));
    assert!(parsed(long.as_bytes()).decode_as::<Hivpps1>().is_err());
    for fields in [
        "J",
        "N:HKCCM::HKIPM",
        "N:HkCCM",
        "N:1CCM",
        "N:HKABCDE",
        "N:@5@HKCCM",
        "X:HKCCM",
    ] {
        assert!(
            parsed(format!("HIVOOS:2:1:1+1+0+0+{fields}'").as_bytes())
                .decode_as::<Hivoos1>()
                .is_err(),
            "{fields}"
        );
    }
    for fields in ["1+0+0+J", "1+0", "1+4+0", "1+0+5", "0001+0+0"] {
        assert!(
            parsed(format!("HIVPAS:2:1:1+{fields}'").as_bytes())
                .decode_as::<Hivpas1>()
                .is_err(),
            "{fields}"
        );
    }
}
