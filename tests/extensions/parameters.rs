//! Checks VOP parameter constraints and their FinTS wire representation.

use finster::{
    field::extensions::vop::parameters::ReportDelivery,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hivoos1, Hivpps1},
    },
    wire::writer::MessageWriter,
};

use super::fixture::parsed;

/// Carries repeated orders, a non-ASCII report format and FinTS delimiters.
const REPORT: &[u8] = b"HIVPPS:2:1:1+0+0+0+9999999:J:S:N:J:urn?:\xfc;?+??:HKCCS:HKCCM'";

/// Checks field order, report codes and outbound report format normalization.
#[test]
fn report_parameters() {
    let mut report = parsed(REPORT).decode_as::<Hivpps1>().expect("valid report");
    assert_eq!(report.delivery, ReportDelivery::Incremental);
    assert_eq!(report.payment_orders, ["HKCCS", "HKCCM"]);
    report.delivery = ReportDelivery::Cumulative;
    report.report_formats = " pain.002 ".into();
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes)
        .write_payload(2, Some(1), &report)
        .expect("valid report");
    assert_eq!(
        bytes,
        b"HIVPPS:2:1:1+0+0+0+9999999:J:V:N:J:pain.002:HKCCS:HKCCM'"
    );
}

/// Requires a payload error under a matching segment header and job prefix.
fn rejects<T: SegmentPayload>(group: &str) {
    let wire = format!("{}:2:1:1+1+0+0+{group}'", T::TYPE);
    assert!(
        matches!(
            parsed(wire.as_bytes()).decode_as::<T>(),
            Err(DecodeError::Payload(_))
        ),
        "{wire}"
    );
}

/// Rejects invalid disclosure flags, order codes and list boundaries.
#[test]
fn malformed_disclosure_parameters() {
    for group in [
        "X:HKCCM",
        "J",
        "N:HKCCM::HKIPM",
        "N:HkCCM",
        "N:1CCM",
        "N:HKABCDE",
        "N:@5@HKCCM",
        "N:HKCCM ",
        "J:HK\rCC",
        "J:HKCCM+HKIPM",
    ] {
        rejects::<Hivoos1>(group);
    }
}

/// Rejects invalid report counts, delivery modes, format lists and order framing.
#[test]
fn malformed_report_parameters() {
    for group in [
        "10000000:J:S:N:J:fmt:HKCCM",
        "00:J:S:N:J:fmt:HKCCM",
        "0:J:X:N:J:fmt:HKCCM",
        "0:J:S:N:Y:fmt:HKCCM",
        "0:J:S:N:J::HKCCM",
        "0:J:S:N:J:fmt; ;fmt:HKCCM",
        "0:J:S:N:J:@3@fmt:HKCCM",
        "0:J:S:N:J:fmt",
        "0:J:S:N:J:fmt :HKCCM",
        "0:J:S:N:J:fmt:HKCCS+HKCCM",
    ] {
        rejects::<Hivpps1>(group);
    }
    rejects::<Hivpps1>(&format!("0:J:S:N:J:{}:HKCCM", "a".repeat(1025)));
}

/// Prevents emitting out-of-range counts, invalid formats or invalid order lists.
#[test]
fn invalid_outbound_report_parameters() {
    let mut report = parsed(REPORT).decode_as::<Hivpps1>().expect("valid report");
    for (limit, formats, orders) in [
        (10_000_000, "fmt", vec!["HKCCM"]),
        (1, "fmt;", vec!["HKCCM"]),
        (1, "fmt", vec![]),
        (1, "fmt", vec!["HKccm"]),
    ] {
        report.max_transactions = limit;
        report.report_formats = formats.into();
        report.payment_orders = orders.into_iter().map(String::from).collect();
        assert!(
            MessageWriter::new(&mut Vec::new())
                .write_payload(2, None, &report)
                .is_err(),
            "{report:?}"
        );
    }
}
