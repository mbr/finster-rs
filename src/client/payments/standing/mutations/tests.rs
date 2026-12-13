//! Standing order mutation wire and acknowledgment fixtures.

use super::{accepted, changed, check_pending, deletion};
use crate::{
    dialog::request::{ResponseCode, ResponseSegments},
    segments::hi::{Hicdb1, Hicdn1, Hicdu1},
    serde::ser::to_body,
    wire::parse_message,
};

#[test]
fn cancel_echoes_binary_and_virtual_dates_only_as_required() {
    let wire = b"HICDB:6:1:3+DE123:BIC+fmt+@6@a+:?'b+ref?+1+20260231:M:1:99+++J+J'";
    let segments = parse_message(wire).expect("inventory fixture");
    for (echo, expected) in [
        (
            true,
            b"+DE123:BIC+fmt+@6@a+:?'b++ref?+1+20260231:M:1:99".as_slice(),
        ),
        (false, b"+DE123:BIC++++ref?+1+20260231:M:1:99".as_slice()),
    ] {
        let item = segments[0].decode_as::<Hicdb1>().expect("inventory row");
        let request = deletion(item.into(), echo).expect("cancellable");
        assert_eq!(to_body(&request).expect("cancel body"), expected);
    }
}

#[test]
fn acceptance_is_not_execution_or_partial_success() {
    let mut r = ResponseSegments {
        data: vec![],
        codes: vec![ResponseCode::new("0010".into(), "accepted".into())],
    };
    assert!(!accepted(&r, &[]).expect("accepted"));
    for extra in ["3001", "0010", "0020"] {
        r.codes.push(ResponseCode::new(extra.into(), String::new()));
        assert!(accepted(&r, &[]).is_err());
        r.codes.pop();
    }
}

/// A change or suspension must identify the order being replaced.
#[test]
fn reassignment_requires_the_original_order_id() {
    for (fields, valid) in [("A", true), ("B+A", true), ("B+C", false), ("B", false)] {
        let wire = format!("HICDN:4:1:3+{fields}'HICDU:5:1:3+{fields}'");
        let rows = parse_message(wire.as_bytes()).expect("acknowledgments");
        for order in [
            rows[0].decode_as::<Hicdn1>().expect("amend").0,
            rows[1].decode_as::<Hicdu1>().expect("suspend").0,
        ] {
            let mut r = ResponseSegments::new();
            r.codes
                .push(ResponseCode::new("0020".into(), "done".into()));
            assert_eq!(changed(&r, order, "A").is_ok(), valid);
        }
    }
}

/// Neither a later change nor a different next execution can be overwritten.
#[test]
fn immediate_change_requires_one_matching_next_execution() {
    let order = |amount: &str| {
        let wire = format!(
            "HICDB:6:1:3+DE123:BIC+fmt+@{}@{amount}+ord+20260101:M:1:1++J'",
            amount.len()
        );
        parse_message(wire.as_bytes()).expect("inventory")[0]
            .decode_as::<Hicdb1>()
            .expect("row")
            .into()
    };
    let original = order("100");
    assert!(check_pending(&original, &[order("100")]).is_ok());
    assert!(check_pending(&original, &[order("100"), order("110")]).is_err());
    assert!(check_pending(&original, &[order("110")]).is_err());
    assert!(check_pending(&original, &[]).is_err());
}
