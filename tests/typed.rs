//! Checks caller-selected decoding without a registry of recognized layouts.

use finster::{
    administration::feedback::Hirms2,
    parse_message,
    segments::{DecodeError, SegmentPayload},
};
use serde::{Deserialize, Serialize};

/// A layout supplied by the caller rather than the crate.
#[derive(Deserialize, Serialize)]
struct Local {
    text: String,
}

impl SegmentPayload for Local {
    const TYPE: &'static str = "XLOCAL";
    const VERSION: u16 = 1;
}

#[test]
fn selects_layouts_without_losing_unknown_segments() {
    let segments =
        parse_message(b"HIRMS:1:2:5+0010::response'HIRMS:2:99:5++@4@a'+b'XLOCAL:3:1+private-text'")
            .expect("valid mixed message");
    let [feedback, newer, local] = segments.as_slice() else {
        panic!("expected three segments");
    };
    let feedback = feedback.decode_as::<Hirms2>().expect("recognized feedback");
    assert_eq!(feedback.entries[0].message.text(), Some("response"));
    assert!(matches!(
        newer.decode_as::<Hirms2>(),
        Err(DecodeError::WrongLayout {
            actual_version: 99,
            ..
        })
    ));
    assert_eq!(newer.reference(), Some(5));
    assert!(newer.is_binary(1, 0));
    assert_eq!(newer.de(1, 0), Some(b"a'+b".as_slice()));
    assert_eq!(
        local.decode_as::<Local>().expect("custom layout").text,
        "private-text"
    );
    assert!(!format!("{segments:#?}").contains("private-text"));
}

/// Separates wire errors from opt-in payload validation failures.
#[test]
fn distinguishes_wire_errors_from_rejected_supported_payloads() {
    let segments = parse_message(b"XLOCAL:1:1'HIRMS:2:2:1+0010::@6@secret'").expect("valid wire");
    let error = segments[1]
        .decode_as::<Hirms2>()
        .expect_err("feedback text cannot be binary");
    assert!(matches!(error, DecodeError::Payload(_)));
    assert!(!format!("{error:?}").contains("secret"));
    assert!(parse_message(b"HIRMS:2:99+unterminated").is_err());
}
