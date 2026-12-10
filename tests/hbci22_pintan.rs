//! Wire examples from HBCI 2.2 PIN/TAN extension v1.01, VI.6.1-3.

mod schema_support;

use finster::segments::{
    DecodeError, SegmentPayload,
    extensions::hbci22_pintan::{di, dk},
};
use schema_support::{decode, encoded};

/// Checks the literal wire layout and both directions of the reference policy.
fn fixture<T: SegmentPayload>(wire: &[u8], reference: Option<u16>) -> T {
    let body = decode::<T>(wire).expect("valid example");
    assert_eq!(encoded(&body, 4, reference).expect("valid write"), wire);
    let end = wire
        .iter()
        .position(|b| matches!(b, b'+' | b'\''))
        .expect("body boundary");
    let mut wrong = format!("{}:4:1", T::TYPE).into_bytes();
    let wrong_reference = if reference.is_none() {
        wrong.extend_from_slice(b":5");
        Some(5)
    } else {
        None
    };
    wrong.extend_from_slice(&wire[end..]);
    invalid::<T>(&wrong);
    assert!(encoded(&body, 4, wrong_reference).is_err());
    body
}

/// Requires a field or header error for the specified segment layout.
fn invalid<T: SegmentPayload>(wire: &[u8]) {
    assert!(
        matches!(decode::<T>(wire), Err(DecodeError::Payload(_))),
        "{} accepted invalid fixture",
        T::TYPE
    );
}

/// Covers each customer order, including both forms of optional fields.
#[test]
fn customer_order_examples() {
    let change = fixture::<dk::Dkpae1>(b"DKPAE:4:1+04321'", None);
    assert!(!format!("{change:?}").contains("04321"));
    assert_eq!(change.pin.expect("replacement PIN").reveal(), "04321");
    assert!(fixture::<dk::Dkpae1>(b"DKPAE:4:1'", None).pin.is_none());
    fixture::<dk::Dktla1>(b"DKTLA:4:1'", None);
    let activation = fixture::<dk::Dktlf1>(b"DKTLF:4:1+4711+1'", None);
    assert!(!format!("{activation:?}").contains("4711"));
    assert_eq!(activation.tan.reveal(), "4711");
    assert_eq!(activation.list_number, Some(1));
    fixture::<dk::Dktlf1>(b"DKTLF:4:1+4711'", None);
    fixture::<dk::Dkpsp1>(b"DKPSP:4:1'", None);
    fixture::<dk::Dkpsa1>(b"DKPSA:4:1'", None);
    fixture::<dk::Dktsp1>(b"DKTSP:4:1'", None);
    fixture::<dk::Dktsp1>(b"DKTSP:4:1+99999999'", None);
    fixture::<dk::Dktaz1>(b"DKTAZ:4:1'", None);
}

/// Covers the parameter examples with their HKVVB references and flattened GDGs.
#[test]
fn bank_parameter_examples() {
    fixture::<di::Dipaes1>(b"DIPAES:4:1:5+1+1'", Some(5));
    fixture::<di::Ditlas1>(b"DITLAS:4:1:5+1+2'", Some(5));
    let activation = fixture::<di::Ditlfs1>(b"DITLFS:4:1:5+1+2+N'", Some(5));
    assert_eq!((activation.max_jobs, activation.min_signatures), (1, 2));
    assert!(!activation.list_number_required);
    fixture::<di::Dipsps1>(b"DIPSPS:4:1:5+1+2'", Some(5));
    fixture::<di::Dipsas1>(b"DIPSAS:4:1:5+1+2'", Some(5));
    fixture::<di::Ditsps1>(b"DITSPS:4:1:5+1+2+N'", Some(5));
    assert!(fixture::<di::Ditsps1>(b"DITSPS:4:1:5+1+2+J'", Some(5)).list_number_required);
    fixture::<di::Ditazs1>(b"DITAZS:4:1:5+1+2'", Some(5));
    let policy = fixture::<di::Dipins1>(
        b"DIPINS:4:1:5+1+1+HKUEB:J:HKKAN:N:HKSUB:J:DKPAE:J:DKTLF:J'",
        Some(5),
    );
    let orders: Vec<_> = policy
        .orders
        .iter()
        .map(|rule| (rule.segment.as_str(), rule.tan_required))
        .collect();
    assert_eq!(
        orders,
        [
            ("HKUEB", true),
            ("HKKAN", false),
            ("HKSUB", true),
            ("DKPAE", true),
            ("DKTLF", true)
        ]
    );
}

/// The example on p. 61 omits the DKTAZ reference required by the p. 60 table.
#[test]
fn tan_list_response_uses_the_normative_header() {
    let list = fixture::<di::Ditaz1>(
        b"DITAZ:4:1:5+A+4711+20010102+8:TAN1:20010509:103020+5:TAN2:20010619:114010+0+0'",
        Some(5),
    );
    assert_eq!(list.status, di::tan_list::ListStatus::Active);
    assert_eq!(list.list_number, 4711);
    assert_eq!(list.created, Some(jiff::civil::date(2001, 1, 2)));
    let reasons: Vec<_> = list.records.iter().map(|record| record.reason).collect();
    assert_eq!(reasons, [8, 5, 0, 0]);
    let first = &list.records[0];
    assert_eq!(first.tan.as_ref().expect("used TAN").reveal(), "TAN1");
    assert!(!format!("{list:?}").contains("TAN1"));
    assert_eq!(first.date, Some(jiff::civil::date(2001, 5, 9)));
    assert_eq!(first.time, Some(jiff::civil::time(10, 30, 20, 0)));
    fixture::<di::Ditaz1>(b"DITAZ:4:1:5+S+1'", Some(5));
    fixture::<di::Ditaz1>(b"DITAZ:4:1:5+V+1++9::20010509:103020'", Some(5));
}

/// Checks the decoded octet limits, numeric widths, and required fields.
#[test]
fn order_field_boundaries() {
    fixture::<dk::Dkpae1>(b"DKPAE:4:1+1234?+\xe4'", None);
    invalid::<dk::Dkpae1>(b"DKPAE:4:1+12345?+\xe4'");
    fixture::<dk::Dktlf1>(
        b"DKTLF:4:1+12345678901234567890123456789012345+99999999'",
        None,
    );
    invalid::<dk::Dktlf1>(b"DKTLF:4:1+123456789012345678901234567890123456'");
    invalid::<dk::Dktlf1>(b"DKTLF:4:1++1'");
    invalid::<dk::Dktlf1>(b"DKTLF:4:1+t+100000000'");
    invalid::<dk::Dktsp1>(b"DKTSP:4:1+1a'");
    invalid::<dk::Dktla1>(b"DKTLA:4:1+extra'");
}

/// Checks mandatory status, valid temporal fields, and parameter group shape.
#[test]
fn bank_field_boundaries() {
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+X+1'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A+100000000'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A+1+20010229'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A+1++10'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A+1++0:TAN'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A+1++8:TAN:20010509:240100'");
    invalid::<di::Ditaz1>(b"DITAZ:4:1:5+A+1++8:123456789012345678901234567890123456'");
    fixture::<di::Dipaes1>(b"DIPAES:4:1:5+0+0'", Some(5));
    fixture::<di::Dipaes1>(b"DIPAES:4:1:5+999+3'", Some(5));
    invalid::<di::Dipaes1>(b"DIPAES:4:1:5+1000+3'");
    invalid::<di::Dipaes1>(b"DIPAES:4:1:5+999+4'");
    invalid::<di::Ditlfs1>(b"DITLFS:4:1:5+1+2'");
    invalid::<di::Ditsps1>(b"DITSPS:4:1:5+1+2+Y'");
    invalid::<di::Ditazs1>(b"DITAZS:4:1:5+1+2+N'");
    invalid::<di::Dipins1>(b"DIPINS:4:1:5+1+1+HK12345:N'");
    invalid::<di::Dipins1>(b"DIPINS:4:1:5+1+1+HKUEB:J:HKKAN'");
    invalid::<di::Dipins1>(b"DIPINS:4:1:5+1+1+HKUEB:J+HKKAN:N'");
}

/// The limit counts TAN groups or operation/flag pairs, not individual fields.
#[test]
fn repeated_data_caps_at_999_entries() {
    for count in [999, 1000] {
        let tans = format!("DITAZ:4:1:5+A+1++{}'", vec!["0"; count].join("+"));
        let rules = format!(
            "DIPINS:4:1:5+1+1+{}'",
            (0..count)
                .map(|i| format!("HK{i:04}:N"))
                .collect::<Vec<_>>()
                .join(":")
        );
        if count == 999 {
            fixture::<di::Ditaz1>(tans.as_bytes(), Some(5));
            fixture::<di::Dipins1>(rules.as_bytes(), Some(5));
        } else {
            invalid::<di::Ditaz1>(tans.as_bytes());
            invalid::<di::Dipins1>(rules.as_bytes());
        }
    }
}
