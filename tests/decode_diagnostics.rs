//! DKB's `HNVSK` and `HITANS` exposed opaque decode errors. These synthetic
//! violations remain invalid even when the bank's own layouts are accepted.

use std::{
    fmt::Debug,
    io,
    sync::{Arc, Mutex},
};

use finster::{
    parse_message,
    segments::{DecodeError, SegmentPayload, hi::Hitans7, hn::Hnvsk3},
    serde::Error,
};
use serde::{Deserialize, Serialize};

/// Captures ordinary diagnostics for one decode on this thread.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("log lock").write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Rejects a framed payload without echoing its marker in errors or logs.
fn rejection<T: Debug + SegmentPayload>(wire: &[u8], number: u16, expected: Error) {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let error = tracing::subscriber::with_default(subscriber, || {
        parse_message(wire).expect("valid framing")[0]
            .decode_as::<T>()
            .expect_err("invalid payload")
    });
    let output = String::from_utf8(log.0.lock().expect("log lock").clone()).expect("UTF-8 log");
    assert!(!format!("{error} {error:?} {output}").contains("canary"));
    assert_eq!(error, DecodeError::Payload(expected));
    let version = format!("version={}", T::VERSION);
    let number = format!("number={number}");
    let reason = expected.to_string();
    assert!(
        output.lines().any(|line| line.contains(T::TYPE)
            && line.contains(&version)
            && line.contains(&number)
            && line.contains(&reason)),
        "{output}"
    );
}

/// A forbidden card ID must identify the PIN/TAN rule and envelope.
#[test]
fn invalid_encryption_identification() {
    rejection::<Hnvsk3>(
        b"HNVSK:998:3+PIN:1+998+1+1:@6@canary:2+1+2:2:13:@1@x:5:1+280:10020030:A:V:0:0+0'",
        998,
        Error::Invalid("PIN/TAN identification"),
    );
}

/// A rejected method must identify its rule and advertisement.
#[test]
fn invalid_tan_input_format() {
    rejection::<Hitans7>(
        b"HITANS:5:7:2+1+1+1+N:N:0:900:2:canary:::Name:6:3:Label:80:N:4:N:0:0:N:N:00:0:N'",
        5,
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
    rejection::<Rejected>(b"XTEST:4:1+canary'", 4, Error::Custom);
}
