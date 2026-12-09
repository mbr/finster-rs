//! Fixture checks for versioned transaction layouts.

use finster::{
    field::business::{encode, transactions::OrderReceipt},
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hicse1, Hiddn1},
        hk::{Hkkaz7, Hkkif7},
    },
    wire::ParsedSegment,
};

/// Parses one syntactically valid segment while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    finster::parse_message(wire)
        .expect("valid wire")
        .pop()
        .expect("segment")
}

/// Checks that the selected layout (not the layout selector) rejects the input.
fn invalid<T: SegmentPayload>(wire: &[u8]) {
    assert!(matches!(
        segment(wire).decode_as::<T>(),
        Err(DecodeError::Payload(_))
    ));
}

/// Changing an order requires the current ID even if the previous ID is known.
#[test]
fn previous_id_cannot_replace_current_id() {
    invalid::<Hiddn1>(b"HIDDN:3:1:2++old'");
}

/// Dated and undated account inquiries have distinct pagination positions.
#[test]
fn account_inquiry_fixtures() {
    let inquiry = segment(b"HKKIF:3:7+::000123::280:11111111+J++resume'")
        .decode_as::<Hkkif7>()
        .expect("undated inquiry");
    assert_eq!(inquiry.0.continuation.as_deref(), Some("resume"));
    let period = segment(b"HKKAZ:3:7+DE001234:TESTDEFF+N++20240229+9999+resume'")
        .decode_as::<Hkkaz7>()
        .expect("dated inquiry");
    assert_eq!(period.0.end, Some(jiff::civil::date(2024, 2, 29)));
    assert_eq!(period.0.inquiry.continuation.as_deref(), Some("resume"));
}

/// Enforces the required account, calendar date and pagination limits.
#[test]
fn rejects_malformed_inquiries() {
    invalid::<Hkkif7>(b"HKKIF:3:7++J'");
    invalid::<Hkkaz7>(b"HKKAZ:3:7+DE001234:TESTDEFF+J+20230229'");
    invalid::<Hkkif7>(b"HKKIF:3:7+DE001234:TESTDEFF+J+10000'");
    invalid::<Hkkif7>(format!("HKKIF:3:7+DE001234:TESTDEFF+J++{}'", "x".repeat(36)).as_bytes());
}

/// Encoding rejects invalid in-memory values as well as malformed input.
#[test]
fn rejects_unrepresentable_inquiry_fields() {
    let mut period = segment(b"HKKAZ:3:7+DE001234:TESTDEFF+J'")
        .decode_as::<Hkkaz7>()
        .expect("inquiry");
    for count in [0, 10000] {
        period.0.inquiry.max_entries = Some(count);
        assert!(encode(&period, 3, None).is_err());
    }
    period.0.inquiry.max_entries = None;
    period.0.start = Some(jiff::civil::date(-1, 1, 1));
    assert!(encode(&period, 3, None).is_err());
}

/// Receipt identifiers are optional but bounded when present.
#[test]
fn receipt_id_limits() {
    for (len, valid) in [(0, false), (99, true), (100, false)] {
        let receipt = Hicse1(OrderReceipt {
            order_id: Some("x".repeat(len)),
        });
        assert_eq!(encode(&receipt, 3, Some(2)).is_ok(), valid);
    }
}
