//! Fixture checks for versioned transaction layouts.

use finster::{
    business::{Error, encode, transactions as tx},
    segments::{DecodeError, SegmentPayload},
    serde::ser::to_body,
    wire::ParsedSegment,
};
use serde::{Serialize, de::DeserializeOwned};

/// Requirements for comparing both codecs on a versioned transaction.
trait Transaction:
    SegmentPayload<DecodeError = Error> + Serialize + DeserializeOwned + Eq + std::fmt::Debug
{
}
impl<T: SegmentPayload<DecodeError = Error> + Serialize + DeserializeOwned + Eq + std::fmt::Debug>
    Transaction for T
{
}

/// Parses one syntactically valid segment while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    finster::parse_message(wire)
        .expect("valid wire")
        .pop()
        .expect("segment")
}

/// Checks that decoding and encoding reproduce a canonical transaction.
fn roundtrip<T: Transaction>(wire: &[u8]) -> T {
    let seg = segment(wire);
    let body = seg.decode_as::<T>().expect("valid transaction");
    let derived = seg.decode_serde_as::<T>().expect("valid Serde transaction");
    assert_eq!(derived, body);
    let end = wire.len() - 1;
    let start = wire.iter().position(|&b| b == b'+').unwrap_or(end);
    assert_eq!(to_body(&derived).expect("Serde encode"), &wire[start..end]);
    assert_eq!(
        encode(&body, seg.seg_num(), seg.reference()).expect("valid body"),
        wire
    );
    body
}

/// Checks that the selected layout (not the layout selector) rejects the input.
fn invalid<T: Transaction>(wire: &[u8]) {
    assert!(segment(wire).decode_serde_as::<T>().is_err());
    assert!(matches!(
        segment(wire).decode_as::<T>(),
        Err(DecodeError::Payload(Error::Invalid(_)))
    ));
}

/// Checks receipts with escaped, omitted, and excess fields.
fn receipt<T: Transaction>() {
    let header = format!("{}:3:{}:1", T::TYPE, T::VERSION);
    roundtrip::<T>(&[header.as_bytes(), b"+fr\xfc??h'"].concat());
    invalid::<T>(format!("{header}+id+old'").as_bytes());
    let omitted = segment(format!("{header}+'").as_bytes());
    let no_id = omitted.decode_as::<T>().expect("omitted ID");
    assert_eq!(omitted.decode_serde_as::<T>().expect("omitted ID"), no_id);
    assert!(to_body(&no_id).expect("empty receipt").is_empty());
    assert_eq!(
        encode(&no_id, 3, Some(1)).expect("receipt"),
        format!("{header}'").as_bytes()
    );
}

/// All order receipt versions have exactly one optional `an ..99` scalar.
#[test]
fn receipt_fixtures() {
    receipt::<tx::Hippe1>();
    receipt::<tx::Hicse1>();
    receipt::<tx::Hicve1>();
    receipt::<tx::Hidse1>();
    receipt::<tx::Hidse2>();
    receipt::<tx::Hidsc1>();
    receipt::<tx::Hibse1>();
    receipt::<tx::Hibse2>();
    receipt::<tx::Hidde1>();
    receipt::<tx::Hicme1>();
    receipt::<tx::Hidme1>();
    receipt::<tx::Hidme2>();
    receipt::<tx::Hidmc1>();
    receipt::<tx::Hibme1>();
    receipt::<tx::Hibme2>();
    assert_eq!(
        segment(b"HIDSE:3:2:1+fr\xfc??h'")
            .decode_as::<tx::Hidse2>()
            .expect("receipt")
            .0
            .order_id
            .as_deref(),
        Some("fr\u{fc}?h")
    );
}

/// Checks changes to orders with and without a current ID.
fn changed<T: Transaction>() {
    let header = format!("{}:3:{}:2", T::TYPE, T::VERSION);
    roundtrip::<T>(format!("{header}+new?+id+old?:id'").as_bytes());
    invalid::<T>(format!("{header}++old'").as_bytes());
}

/// Changing an order requires the current ID even if the previous ID is known.
#[test]
fn changed_order_fixtures() {
    changed::<tx::Hicsa1>();
    changed::<tx::Hicdn1>();
    changed::<tx::Hicdu1>();
    changed::<tx::Hidsa1>();
    changed::<tx::Hibsa1>();
    changed::<tx::Hiddn1>();
    changed::<tx::Hiddu1>();
    assert_eq!(
        segment(b"HIDDN:3:1:2+new?+id+old?:id'")
            .decode_as::<tx::Hiddn1>()
            .expect("changed order")
            .0,
        tx::ChangedOrder {
            order_id: "new+id".into(),
            previous_order_id: Some("old:id".into())
        }
    );
}

/// Dated and undated account inquiries have distinct pagination positions.
#[test]
fn account_inquiry_fixtures() {
    roundtrip::<tx::Hkkif3>(b"HKKIF:3:3+::000123::280:11111111+J++resume?+1'");
    roundtrip::<tx::Hkkif4>(b"HKKIF:3:4+::000123::280:11111111+J++resume?+1'");
    roundtrip::<tx::Hkkif5>(b"HKKIF:3:5+::000123::280:11111111+J++resume?+1'");
    roundtrip::<tx::Hkkif6>(b"HKKIF:3:6+::000123::280:11111111+J++resume?+1'");
    roundtrip::<tx::Hkkif7>(b"HKKIF:3:7+::000123::280:11111111+J++resume?+1'");
    roundtrip::<tx::Hkkan7>(b"HKKAN:3:7+::000123::280:11111111+J++resume?+1'");
    for inquiry in [
        roundtrip::<tx::Hkkaz7>(b"HKKAZ:3:7+DE001234:TESTDEFF+N++20240229+9999+resume?+1'").0,
        roundtrip::<tx::Hkuta1>(b"HKUTA:3:1+DE001234:TESTDEFF+N++20240229+9999+resume?+1'").0,
        roundtrip::<tx::Hkuta2>(b"HKUTA:3:2+DE001234:TESTDEFF+N++20240229+9999+resume?+1'").0,
    ] {
        assert_eq!(inquiry.end.expect("end date").to_string(), "2024-02-29");
        assert!(inquiry.start.is_none());
        assert_eq!(inquiry.inquiry.max_entries, Some(9999));
        assert_eq!(inquiry.inquiry.continuation.as_deref(), Some("resume+1"));
        assert!(!inquiry.inquiry.all_accounts);
    }
}

/// The all-accounts flag does not make the account optional.
#[test]
fn rejects_malformed_inquiries() {
    invalid::<tx::Hkkif7>(b"HKKIF:3:7++J'");
    invalid::<tx::Hkkif7>(b"HKKIF:3:7+DE001234:TESTDEFF+Y'");
    invalid::<tx::Hkkif7>(b"HKKIF:3:7+DE001234:TESTDEFF+J+01'");
    invalid::<tx::Hkkaz7>(b"HKKAZ:3:7+DE001234:TESTDEFF+J+20230229'");
    invalid::<tx::Hkkaz7>(b"HKKAZ:3:7+DE001234:TESTDEFF+J++++@1@A'");
    invalid::<tx::Hkkif7>(b"HKKIF:3:7+DE001234:TESTDEFF+J+10000'");
    invalid::<tx::Hkkif7>(format!("HKKIF:3:7+DE001234:TESTDEFF+J++{}'", "x".repeat(36)).as_bytes());
}

/// Encoding rejects invalid in-memory values as well as malformed input.
#[test]
fn rejects_unrepresentable_inquiry_fields() {
    let mut period = roundtrip::<tx::Hkkaz7>(b"HKKAZ:3:7+DE001234:TESTDEFF+J'");
    for count in [0, 10000] {
        period.0.inquiry.max_entries = Some(count);
        assert!(encode(&period, 3, None).is_err());
        assert!(to_body(&period).is_err());
    }
    period.0.inquiry.max_entries = None;
    period.0.start = Some(jiff::civil::date(-1, 1, 1));
    assert!(encode(&period, 3, None).is_err());
    assert!(to_body(&period).is_err());
}

/// Known bodies reject bad framing and widths; other layouts fail selection.
#[test]
fn rejects_noncanonical_or_unmodeled_fields() {
    invalid::<tx::Hicsa1>(b"HICSA:3:1:2+@2@id'");
    invalid::<tx::Hicsa1>(b"HICSA:3:1:2+new:a'");
    invalid::<tx::Hicsa1>(b"HICSA:3:1:2+new+old+'");
    invalid::<tx::Hicse1>(b"HICSE:3:1:2+\x00'");
    invalid::<tx::Hicse1>(b"HICSE:3:1+id'");
    invalid::<tx::Hkkif7>(b"HKKIF:3:7:2+DE001234:TESTDEFF+J'");
    assert!(matches!(
        segment(b"HICSA:3:9+@2@id'").decode_as::<tx::Hicse1>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    for id in ["x".repeat(100), "\u{20ac}".into(), String::new()] {
        let invalid = tx::Hicse1(tx::OrderReceipt { order_id: Some(id) });
        assert!(encode(&invalid, 3, Some(2)).is_err());
        assert!(to_body(&invalid).is_err());
    }
    let body = tx::Hicse1(tx::OrderReceipt {
        order_id: Some("x".repeat(99)),
    });
    assert!(encode(&body, 999, Some(999)).is_ok());
    assert!(encode(&body, 3, None).is_err());
    assert!(encode(&body, 0, Some(2)).is_err());
    assert!(encode(&body, 1, Some(1000)).is_err());
    let inquiry = segment(b"HKKIF:3:7+DE001234:TESTDEFF+J'")
        .decode_as::<tx::Hkkif7>()
        .expect("inquiry");
    assert!(encode(&inquiry, 3, Some(2)).is_err());
}
