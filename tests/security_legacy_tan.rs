//! Independent archived layouts transcribed from PIN/TAN E.1's format tables.

use finster::{
    parse_message,
    segments::{
        DecodeError, Segment, SegmentPayload,
        hi::{Hitan1, Hitan2, Hitan3, Hitan4, Hitan5},
        hk::{Hktan1, Hktan2, Hktan3, Hktan4, Hktan5},
    },
    wire::{ParsedSegment, writer::MessageWriter},
};
use sec::Secret;

/// Parses one independent fixture.
fn parse(bytes: &[u8]) -> ParsedSegment {
    parse_message(bytes).expect("valid wire fixture").remove(0)
}

/// Checks that an absent middle challenge parameter does not shift the next one.
#[test]
fn challenge_parameters_keep_their_positions() {
    let request = parse(b"HKTAN:7:2+1+++list+J++12+alpha::bravo'")
        .decode_as::<Hktan2>()
        .expect("valid challenge parameters");
    assert_eq!(request.challenge_class, Some(12));
    let parameters: Vec<_> = request
        .parameters
        .iter()
        .map(|slot| slot.as_ref().map(|value| value.reveal().as_str()))
        .collect();
    assert_eq!(parameters, [Some("alpha"), None, Some("bravo")]);
}

/// Requires a payload error rather than a layout mismatch.
fn invalid_body<T: SegmentPayload>(bytes: &[u8]) {
    assert!(
        matches!(parse(bytes).decode_as::<T>(), Err(DecodeError::Payload(_))),
        "{bytes:?}"
    );
}

/// Only the bank response carries a reference to the original request.
#[test]
fn rejects_referenced_request_and_unreferenced_response() {
    invalid_body::<Hktan3>(b"HKTAN:7:3:1+4'");
    invalid_body::<Hitan3>(b"HITAN:9:3+2++order'");
}

/// Checks inclusive limits using unescaped Latin-1 octets.
fn challenge_limit<T: SegmentPayload>(limit: usize) {
    let mut bytes = format!("HITAN:2:{}:1+1+++", T::VERSION).into_bytes();
    bytes.extend(std::iter::repeat_n(0xe4, limit));
    bytes.push(b'\'');
    parse(&bytes)
        .decode_as::<T>()
        .expect("inclusive challenge limit");
    bytes.insert(bytes.len() - 1, 0xe4);
    invalid_body::<T>(&bytes);
}

/// Checks the versions that introduce new challenge limits.
#[test]
fn challenge_limits_follow_the_segment_version() {
    challenge_limit::<Hitan1>(256);
    challenge_limit::<Hitan2>(999);
    challenge_limit::<Hitan4>(2048);
}

/// Validates modified payloads before writing any bytes.
#[test]
fn writer_rejects_fields_for_the_wrong_process() {
    let mut request = parse(b"HKTAN:3:3+2++private-ref++N+J+++reader'")
        .decode_as::<Hktan3>()
        .expect("request");
    assert!(!format!("{request:?}").contains("private-ref"));
    request.process = 3;
    let mut response = parse(b"HITAN:4:2:3+2++ref++++compare'")
        .decode_as::<Hitan2>()
        .expect("response");
    assert!(!format!("{response:?}").contains("compare"));
    response.order_hash = Some(Secret::new(vec![0]));
    let mut buf = b"prefix".to_vec();
    assert!(
        Segment::new(3, request)
            .write_to(&mut MessageWriter::new(&mut buf))
            .is_err()
    );
    assert_eq!(buf, b"prefix");
    assert!(
        MessageWriter::new(&mut buf)
            .write_payload(4, Some(3), &response)
            .is_err()
    );
    assert_eq!(buf, b"prefix");
}

/// Archived account slots must reject padding rather than trim an identifier.
#[test]
fn write_rejects_account_padding() {
    let mut request = parse(b"HKTAN:7:4+1++++N++IBAN:BIC'")
        .decode_as::<Hktan4>()
        .expect("valid account");
    request.sms_account.as_mut().expect("SMS account").iban = Some(Secret::new(" IBAN".into()));
    let mut out = Vec::new();
    assert!(
        Segment::new(7, request)
            .write_to(&mut MessageWriter::new(&mut out))
            .is_err()
    );
}

/// Checks version-specific and process-dependent exclusions.
#[test]
fn rejects_mismatched_archived_fields() {
    invalid_body::<Hktan1>(b"HKTAN:1:1+1+private+++J'");
    invalid_body::<Hktan1>(b"HKTAN:1:1+1++ref++N'");
    invalid_body::<Hktan1>(b"HKTAN:1:1+3++ref++N'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+2++ref++N++1'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+2++ref++N+1'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+1++++N+++x'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+2++ref++N++++reader'");
    invalid_body::<Hktan4>(b"HKTAN:1:4+1++++N+++01'");
    invalid_body::<Hktan5>(b"HKTAN:1:5+1++++++N'");
    invalid_body::<Hitan2>(b"HITAN:2:2:1+1+++challenge+++compare'");
    invalid_body::<Hitan3>(b"HITAN:2:3:1+2++'");
    invalid_body::<Hitan4>(b"HITAN:2:4:1+2++ref++@1@x'");
    invalid_body::<Hitan4>(b"HITAN:2:4:1+4++ref+challenge+@0@'");
    invalid_body::<Hitan4>(b"HITAN:2:4:1+4++ref+challenge++20230229:123456'");
    invalid_body::<Hitan5>(b"HITAN:2:5:1+S++ref'");
    invalid_body::<Hitan5>(b"HITAN:2:5:1+4++ref+challenge++20240101'");
}
