//! Standing order mutation wire and acknowledgment fixtures.

use super::{accepted, deletion};
use crate::{
    dialog::request::{ResponseCode, ResponseSegments},
    segments::hi::Hicdb1,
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
    assert!(!accepted(&r).expect("accepted"));
    r.codes
        .push(ResponseCode::new("3001".into(), "incomplete".into()));
    assert!(accepted(&r).is_err());
}
