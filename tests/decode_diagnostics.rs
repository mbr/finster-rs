//! DKB's `HNVSK` and `HITANS` exposed opaque decode errors. These synthetic
//! violations remain invalid even when the bank's own layouts are accepted.

use std::fmt::Debug;

use finster::{
    parse_message,
    segments::{DecodeError, SegmentPayload, hi::Hitans7, hn::Hnvsk3},
    serde::Error,
};
use serde::{Deserialize, Serialize};

/// Rejects a framed payload without echoing its marker in the error.
fn rejection<T: Debug + SegmentPayload>(wire: &[u8], expected: Error) {
    let error = parse_message(wire).expect("valid framing")[0]
        .decode_as::<T>()
        .expect_err("invalid payload");
    assert!(!format!("{error} {error:?}").contains("canary"));
    assert_eq!(error, DecodeError::Payload(expected));
}

/// A forbidden card ID must identify the PIN/TAN rule.
#[test]
fn invalid_encryption_identification() {
    rejection::<Hnvsk3>(
        b"HNVSK:998:3+PIN:1+998+1+1:@6@canary:2+1+2:2:13:@1@x:5:1+280:10020030:A:V:0:0+0'",
        Error::Invalid("PIN/TAN identification"),
    );
}

/// A rejected method must identify the invalid TAN input format.
#[test]
fn invalid_tan_input_format() {
    rejection::<Hitans7>(
        b"HITANS:5:7:2+1+1+1+N:N:0:900:2:canary:::Name:6:3:Label:80:N:4:N:0:0:N:N:00:0:N'",
        Error::Invalid("TAN input"),
    );
}

/// A caller-defined layout whose Serde error includes the received value.
#[derive(Debug, Deserialize, Serialize)]
#[serde(try_from = "(String,)")]
struct Rejected;

impl TryFrom<(String,)> for Rejected {
    type Error = String;

    fn try_from((value,): (String,)) -> Result<Self, String> {
        Err(value)
    }
}

impl SegmentPayload for Rejected {
    const TYPE: &'static str = "XTEST";
    const VERSION: u16 = 1;
}

/// Segment diagnostics must still discard arbitrary Serde messages.
#[test]
fn untrusted_serde_reason_stays_private() {
    rejection::<Rejected>(b"XTEST:4:1+canary'", Error::Custom);
}
