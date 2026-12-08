//! Cross-checks grouped BPD against chapter C/D tables and Formals examples.

use finster::{
    catalog::{
        CatalogError,
        retention::{LAYOUTS, Retention},
    },
    parse_message,
};

/// Parses a single framed body independently of catalog dispatch.
fn decode(wire: &str) -> Result<Option<Retention>, CatalogError> {
    Retention::decode(&parse_message(wire.as_bytes()).expect("valid framing")[0])
}

/// Round-trips each chapter C version with its corresponding chapter D group.
#[test]
fn exact_versions_and_field_order() {
    let fixtures = [
        ("HICDLS", 1, "0:7:J:N"),
        ("HICSAS", 1, "3:9999"),
        ("HICSES", 1, "0:0"),
        ("HIDSBS", 1, "N:J:365"),
        ("HIFDLS", 3, "J:30"),
        ("HIOANS", 2, "J:180"),
        ("HIOANS", 3, "N::99"),
        ("HIOANS", 4, "J"),
        ("HIPPLS", 1, "2:7:N"),
        ("HIWDUS", 5, "9999"),
        ("HIWOHS", 3, "J:60"),
        ("HIWSOS", 3, "J:180:1:2:3:4:5:6"),
        ("HIWSOS", 4, "N:J::7"),
        ("HIWSOS", 5, "J:N"),
    ];
    assert_eq!(LAYOUTS.len(), fixtures.len());
    for (id, version, fields) in fixtures {
        assert!(LAYOUTS.contains(&(id, version)));
        // Header and prefix match the Formals order inquiry examples.
        let wire = format!("{id}:6:{version}:5+1+2+1+{fields}'");
        let body = decode(&wire).expect("valid fields").expect("supported");
        if let Retention::Hiwsos4(p) = &body {
            assert!(!p.group.own_orders_selectable);
            assert!(p.group.permits_order_information);
            assert_eq!(p.group.limits.lookback_days, None);
            assert_eq!(p.group.limits.permitted_queries, [7]);
        }
        if let Retention::Hidsbs1(p) = &body {
            assert!(!p.group.permits_entry_limit);
            assert!(p.group.permits_date_range);
            assert_eq!(p.group.retention_days.0, 365);
        }
        assert_eq!(body.encode(6, Some(5)).expect("encodable"), wire.as_bytes());
        assert_eq!(body.encode(6, None), Err(CatalogError), "{id}:{version}");
        let missing_reference = format!("{id}:6:{version}+1+2+1+{fields}'");
        assert_eq!(
            decode(&missing_reference),
            Err(CatalogError),
            "{id}:{version}"
        );
    }
    for wire in ["HIFDLS:4:2:5+1+2+1'", "HIWDUS:6:6:5+1+2+60'", "HIWSOS:6:6'"] {
        assert_eq!(decode(wire), Ok(None));
    }
}

/// Rejects invalid domains, extra fields, and binary tags on text scalars.
#[test]
fn rejects_malformed_recognized_layouts() {
    for wire in [
        "HIDSBS:1:1:1+1+0+0+J:N:0'",
        "HIFDLS:1:3:1+1+0+0+J:01'",
        "HIFDLS:1:3:1+1+0+0+J:@1@1'",
        "HIFDLS:1:3:1+1+0+0+N:5:1'",
        "HIFDLS:1:3:1+1+0+0+N+'",
        "HIFDLS:1:3:1+1+0+0'",
        "HIWSOS:1:3:1+1+0+0+J::100'",
        "HIWSOS:1:3:1+1+0+0+J:99:2::7'",
        "HIFDLS:1:3:1+1+0+0+N::'",
        "HIFDLS:1:3:1+1+0+0+N:@0@'",
        "HIWSOS:1:3:1+1+0+0+J:1'",
        "HIWSOS:1:3:1+1+0+0+J:@0@:2'",
        "HIWSOS:1:4:1+1+0+0+J:9'",
        "HIWDUS:1:5:1+1+0+0+10000'",
        "HIPPLS:1:1:1+1+0+0+7:6:N'",
        "HIWOHS:1:3:1+1+0+0+1'",
        "HIWOHS:1:3:1+1+0+0+J:1000'",
    ] {
        assert_eq!(decode(wire), Err(CatalogError), "{wire}");
    }
    for wire in ["HIFDLS:1:3:1+1+0+0+N'", "HIWOHS:1:3:1+1+0+0+N:0'"] {
        assert_eq!(
            decode(wire)
                .expect("valid")
                .expect("known")
                .encode(1, Some(1))
                .expect("encodable"),
            wire.as_bytes()
        );
    }
}

/// Accepts unshortened optional tails but writes only significant positions.
#[test]
fn shortens_trailing_omissions() {
    for (id, version, received, canonical) in [
        ("HIFDLS", 3, "J:", "J"),
        ("HIWOHS", 3, "N:", "N"),
        ("HIOANS", 2, "J::", "J"),
        ("HIWSOS", 4, "J:N:", "J:N"),
        ("HIWSOS", 3, "J::2:3:", "J::2:3"),
    ] {
        let prefix = format!("{id}:1:{version}:1+1+0+0+");
        let p = decode(&format!("{prefix}{received}'"))
            .expect("legal omission")
            .expect("known");
        assert_eq!(
            p.encode(1, Some(1)).expect("encodable"),
            format!("{prefix}{canonical}'").as_bytes()
        );
    }
}

/// Checks repeat cardinality, including caller-built values before encoding.
#[test]
fn validates_query_list_on_both_paths() {
    let prefix = "HIWSOS:1:5:1+1+0+0+J:N:999";
    let wire = format!("{prefix}{}'", ":99".repeat(99));
    let Retention::Hiwsos5(mut p) = decode(&wire).expect("valid").expect("known") else {
        panic!("wrong version")
    };
    assert_eq!(p.group.limits.permitted_queries.len(), 99);
    p.group.limits.permitted_queries.push(1);
    assert_eq!(Retention::Hiwsos5(p).encode(1, Some(1)), Err(CatalogError));
    assert_eq!(
        decode(&format!("{prefix}{}'", ":99".repeat(100))),
        Err(CatalogError)
    );
}
