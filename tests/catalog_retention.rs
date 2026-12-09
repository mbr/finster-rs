//! Checks retention, scheduling, and order inquiry parameter groups.

use finster::{
    catalog::{
        CatalogError,
        retention::{
            Hicsas1, Hidsbs1, Hifdls3, Hioans4, Hippls1, Hiwdus5, Hiwohs3, Hiwsos3, Hiwsos4,
            Hiwsos5,
        },
    },
    parse_message,
    segments::{DecodeError, SegmentPayload},
};

/// Parses one segment and checks it against the requested layout.
fn decode<T: SegmentPayload>(wire: &str) -> Result<T, DecodeError> {
    parse_message(wire.as_bytes()).expect("valid framing")[0].decode_as::<T>()
}

/// Checks that malformed fields in a matching layout are rejected.
fn reject<T: SegmentPayload>(wire: &str) {
    assert!(
        matches!(decode::<T>(wire), Err(DecodeError::Payload(_))),
        "{wire}"
    );
}

/// Distinguishes the chapter C document list from the older Formals example.
#[test]
fn document_list_retention_belongs_to_version_three() {
    let doc = decode::<Hifdls3>("HIFDLS:4:3:5+1+2+1+J:30'").expect("document list parameters");
    assert_eq!(
        doc.0.group.retention_days.expect("advertised retention").0,
        30
    );
    assert!(matches!(
        decode::<Hifdls3>("HIFDLS:4:2:5+1+2+1'"),
        Err(DecodeError::WrongLayout { .. })
    ));
}

/// Checks the extra order-information flag before the query limits in version four.
#[test]
fn status_inquiry_adds_order_information_flag() {
    let Hiwsos3(earlier) = decode::<Hiwsos3>("HIWSOS:6:3:5+1+2+1+N::7'").expect("version three");
    let Hiwsos4(later) = decode::<Hiwsos4>("HIWSOS:6:4:5+1+2+1+N:J::7'").expect("version four");
    assert!(!later.group.own_orders_selectable);
    assert!(later.group.permits_order_information);
    assert_eq!(later.group.limits.lookback_days, None);
    assert_eq!(later.group.limits.permitted_queries, [7]);
    assert_eq!(earlier.group.limits, later.group.limits);
}

/// Rejects invalid day ranges, query codes, and gaps between queries.
#[test]
fn rejects_malformed_recognized_layouts() {
    reject::<Hidsbs1>("HIDSBS:1:1:1+1+0+0+J:N:0'");
    reject::<Hiwdus5>("HIWDUS:1:5:1+1+0+0+10000'");
    reject::<Hiwohs3>("HIWOHS:1:3:1+1+0+0+J:1000'");
    reject::<Hippls1>("HIPPLS:1:1:1+1+0+0+7:6:N'");
    reject::<Hiwsos3>("HIWSOS:1:3:1+1+0+0+J::100'");
    reject::<Hiwsos3>("HIWSOS:1:3:1+1+0+0+J:99:2::7'");
    reject::<Hiwsos3>("HIWSOS:1:3:1+1+0+0+J:1'");
}

/// Checks repeat cardinality, including caller-built values before encoding.
#[test]
fn enforces_query_limit_on_input_and_output() {
    let prefix = "HIWSOS:1:5:1+1+0+0+J:N:999";
    let wire = format!("{prefix}{}'", ":99".repeat(99));
    let mut inquiry = decode::<Hiwsos5>(&wire).expect("99 queries permitted");
    assert_eq!(inquiry.0.group.limits.permitted_queries.len(), 99);
    inquiry.0.group.limits.permitted_queries.push(1);
    assert_eq!(inquiry.encode(1, Some(1)), Err(CatalogError));
    reject::<Hiwsos5>(&format!("{prefix}{}'", ":99".repeat(100)));
    reject::<Hiwsos5>(&format!("{prefix}{}'", ":".repeat(100)));
}

/// Rejects out-of-domain values even when callers construct them directly.
#[test]
fn rejects_invalid_caller_built_fields() {
    let mut inquiry = decode::<Hioans4>("HIOANS:1:4:1+1+0+0+N'").expect("valid inquiry");
    inquiry.0.group.limits.lookback_days = Some(1);
    assert!(inquiry.encode(1, Some(1)).is_err());
    inquiry.0.group.limits.lookback_days = None;
    inquiry.0.group.limits.permitted_queries.push(100);
    assert!(inquiry.encode(1, Some(1)).is_err());
    let mut window = decode::<Hicsas1>("HICSAS:1:1:1+1+0+0+0:7'").expect("valid window");
    for (minimum, maximum) in [(7, 6), (0, 10000)] {
        window.0.group.minimum_days = minimum;
        window.0.group.maximum_days = maximum;
        assert!(window.encode(1, Some(1)).is_err());
    }
    let mut retention = decode::<Hiwdus5>("HIWDUS:1:5:1+1+0+0+1'").expect("valid retention");
    for n in [0, 10000] {
        retention.0.group.0 = n;
        assert!(retention.encode(1, Some(1)).is_err());
    }
    let mut history = decode::<Hiwohs3>("HIWOHS:1:3:1+1+0+0+N:0'").expect("valid history");
    history.0.group.lookback_days.as_mut().expect("present").0 = 1000;
    assert!(history.encode(1, Some(1)).is_err());
}
