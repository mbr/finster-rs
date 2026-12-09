//! Cross-checks grouped BPD against chapter C/D tables and Formals examples.

use finster::{
    catalog::{
        CatalogError,
        retention::{
            Hicdls1, Hicsas1, Hicses1, Hidsbs1, Hifdls3, Hioans2, Hioans3, Hioans4, Hippls1,
            Hiwdus5, Hiwohs3, Hiwsos3, Hiwsos4, Hiwsos5,
        },
    },
    parse_message,
    segments::{DecodeError, SegmentPayload},
    serde::ser::to_body,
};

/// Supports comparisons of a concrete layout across both codec paths.
trait Fixture:
    SegmentPayload<DecodeError = CatalogError>
    + serde::de::DeserializeOwned
    + serde::Serialize
    + PartialEq
    + std::fmt::Debug
{
}
impl<T> Fixture for T where
    T: SegmentPayload<DecodeError = CatalogError>
        + serde::de::DeserializeOwned
        + serde::Serialize
        + PartialEq
        + std::fmt::Debug
{
}

/// Parses a single framed body and compares both checked decode paths.
fn decode<T: Fixture>(wire: &str) -> Result<T, DecodeError<CatalogError>> {
    let parsed = parse_message(wire.as_bytes()).expect("valid framing");
    let legacy = parsed[0].decode_as::<T>();
    let serde = parsed[0].decode_serde_as::<T>();
    assert_eq!(legacy.as_ref().ok(), serde.as_ref().ok(), "{wire}");
    legacy
}

/// Checks that malformed fields in a matching layout are rejected.
fn reject<T: Fixture>(wire: &str) {
    assert!(
        matches!(decode::<T>(wire), Err(DecodeError::Payload(CatalogError))),
        "{wire}"
    );
}

/// Encodes a fixture with its concrete reference policy.
type Encoder<T> = fn(&T, u16, Option<u16>) -> Result<Vec<u8>, CatalogError>;

/// Checks both reference paths using the Formals order inquiry header.
fn check<T: Fixture>(id: &str, version: u16, fields: &str, encode: Encoder<T>) -> T {
    let wire = format!("{id}:6:{version}:5+1+2+1+{fields}'");
    let body = decode::<T>(&wire).expect("valid fields");
    assert_eq!(
        encode(&body, 6, Some(5)).expect("encodable"),
        wire.as_bytes()
    );
    assert_eq!(
        to_body(&body).expect("Serde encode"),
        format!("+1+2+1+{fields}").as_bytes()
    );
    assert_eq!(encode(&body, 6, None), Err(CatalogError), "{id}:{version}");
    reject::<T>(&format!("{id}:6:{version}+1+2+1+{fields}'"));
    body
}

/// Round-trips each chapter C version with its corresponding chapter D group.
#[test]
fn exact_versions_and_field_order() {
    check("HICDLS", 1, "0:7:J:N", Hicdls1::encode);
    check("HICSAS", 1, "3:9999", Hicsas1::encode);
    check("HICSES", 1, "0:0", Hicses1::encode);
    let Hidsbs1(p) = check("HIDSBS", 1, "N:J:365", Hidsbs1::encode);
    assert!(!p.group.permits_entry_limit);
    assert!(p.group.permits_date_range);
    assert_eq!(p.group.retention_days.0, 365);
    check("HIFDLS", 3, "J:30", Hifdls3::encode);
    check("HIOANS", 2, "J:180", Hioans2::encode);
    check("HIOANS", 3, "N::99", Hioans3::encode);
    check("HIOANS", 4, "J", Hioans4::encode);
    check("HIPPLS", 1, "2:7:N", Hippls1::encode);
    check("HIWDUS", 5, "9999", Hiwdus5::encode);
    check("HIWOHS", 3, "J:60", Hiwohs3::encode);
    check("HIWSOS", 3, "J:180:1:2:3:4:5:6", Hiwsos3::encode);
    let Hiwsos4(p) = check("HIWSOS", 4, "N:J::7", Hiwsos4::encode);
    assert!(!p.group.own_orders_selectable);
    assert!(p.group.permits_order_information);
    assert_eq!(p.group.limits.lookback_days, None);
    assert_eq!(p.group.limits.permitted_queries, [7]);
    check("HIWSOS", 5, "J:N", Hiwsos5::encode);
    assert!(matches!(
        decode::<Hifdls3>("HIFDLS:4:2:5+1+2+1'"),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(matches!(
        decode::<Hiwdus5>("HIWDUS:6:6:5+1+2+60'"),
        Err(DecodeError::WrongLayout { .. })
    ));
    assert!(matches!(
        decode::<Hiwsos5>("HIWSOS:6:6'"),
        Err(DecodeError::WrongLayout { .. })
    ));
}

/// Rejects invalid domains, extra fields, and binary tags on text scalars.
#[test]
fn rejects_malformed_recognized_layouts() {
    reject::<Hidsbs1>("HIDSBS:1:1:1+1+0+0+J:N:0'");
    for wire in [
        "HIFDLS:1:3:1+1+0+0+J:01'",
        "HIFDLS:1:3:1+1+0+0+J:@1@1'",
        "HIFDLS:1:3:1+1+0+0+N:5:1'",
        "HIFDLS:1:3:1+1+0+0+N+'",
        "HIFDLS:1:3:1+1+0+0'",
        "HIFDLS:1:3:1+1+0+0+N::'",
        "HIFDLS:1:3:1+1+0+0+N:@0@'",
    ] {
        reject::<Hifdls3>(wire);
    }
    for wire in [
        "HIWSOS:1:3:1+1+0+0+J::100'",
        "HIWSOS:1:3:1+1+0+0+J:99:2::7'",
        "HIWSOS:1:3:1+1+0+0+J:1'",
        "HIWSOS:1:3:1+1+0+0+J:@0@:2'",
    ] {
        reject::<Hiwsos3>(wire);
    }
    reject::<Hiwsos4>("HIWSOS:1:4:1+1+0+0+J:9'");
    reject::<Hiwdus5>("HIWDUS:1:5:1+1+0+0+10000'");
    reject::<Hippls1>("HIPPLS:1:1:1+1+0+0+7:6:N'");
    reject::<Hiwohs3>("HIWOHS:1:3:1+1+0+0+1'");
    reject::<Hiwohs3>("HIWOHS:1:3:1+1+0+0+J:1000'");
}

/// Checks a received tail against its canonical representation.
fn canonical<T: Fixture>(received: &str, expected: &str, encode: Encoder<T>) {
    let prefix = format!("{}:1:{}:1+1+0+0+", T::TYPE, T::VERSION);
    let p = decode::<T>(&format!("{prefix}{received}'")).expect("legal fields");
    assert_eq!(
        to_body(&p).expect("Serde encode"),
        format!("+1+0+0+{expected}").as_bytes()
    );
    assert_eq!(
        encode(&p, 1, Some(1)).expect("encodable"),
        format!("{prefix}{expected}'").as_bytes()
    );
}

/// Accepts unshortened optional tails but writes only significant positions.
#[test]
fn shortens_trailing_omissions() {
    canonical("N", "N", Hifdls3::encode);
    canonical("N:0", "N:0", Hiwohs3::encode);
    canonical("J:", "J", Hifdls3::encode);
    canonical("N:", "N", Hiwohs3::encode);
    canonical("J::", "J", Hioans2::encode);
    canonical("J:N:", "J:N", Hiwsos4::encode);
    canonical("J::2:3:", "J::2:3", Hiwsos3::encode);
}

/// Checks repeat cardinality, including caller-built values before encoding.
#[test]
fn validates_query_list_on_both_paths() {
    let prefix = "HIWSOS:1:5:1+1+0+0+J:N:999";
    let wire = format!("{prefix}{}'", ":99".repeat(99));
    let Hiwsos5(mut p) = decode::<Hiwsos5>(&wire).expect("valid");
    assert_eq!(p.group.limits.permitted_queries.len(), 99);
    p.group.limits.permitted_queries.push(1);
    let invalid = Hiwsos5(p);
    assert!(to_body(&invalid).is_err());
    assert_eq!(invalid.encode(1, Some(1)), Err(CatalogError));
    reject::<Hiwsos5>(&format!("{prefix}{}'", ":99".repeat(100)));
    reject::<Hiwsos5>(&format!("{prefix}{}'", ":".repeat(100)));
}

/// Rejects out-of-domain values even when callers construct them directly.
#[test]
fn rejects_invalid_caller_built_fields() {
    let mut inquiry = decode::<Hioans4>("HIOANS:1:4:1+1+0+0+N'").expect("valid inquiry");
    inquiry.0.group.limits.lookback_days = Some(1);
    assert!(to_body(&inquiry).is_err());
    assert!(inquiry.encode(1, Some(1)).is_err());
    inquiry.0.group.limits.lookback_days = None;
    inquiry.0.group.limits.permitted_queries.push(100);
    assert!(to_body(&inquiry).is_err());
    assert!(inquiry.encode(1, Some(1)).is_err());
    let mut window = decode::<Hicsas1>("HICSAS:1:1:1+1+0+0+0:7'").expect("valid window");
    for (minimum, maximum) in [(7, 6), (0, 10000)] {
        window.0.group.minimum_days = minimum;
        window.0.group.maximum_days = maximum;
        assert!(to_body(&window).is_err());
        assert!(window.encode(1, Some(1)).is_err());
    }
    let mut retention = decode::<Hiwdus5>("HIWDUS:1:5:1+1+0+0+1'").expect("valid retention");
    for n in [0, 10000] {
        retention.0.group.0 = n;
        assert!(to_body(&retention).is_err());
        assert!(retention.encode(1, Some(1)).is_err());
    }
    let mut history = decode::<Hiwohs3>("HIWOHS:1:3:1+1+0+0+N:0'").expect("valid history");
    history.0.group.lookback_days.as_mut().expect("present").0 = 1000;
    assert!(to_body(&history).is_err());
    assert!(history.encode(1, Some(1)).is_err());
}
