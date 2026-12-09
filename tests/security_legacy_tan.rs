//! Independent archived layouts transcribed from PIN/TAN E.1's format tables.

use finster::{
    parse_message,
    security::legacy_tan::{
        Hitan1, Hitan2, Hitan3, Hitan4, Hitan5, Hktan1, Hktan2, Hktan3, Hktan4, Hktan5,
    },
    segments::{DecodeError, Segment, SegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};
use sec::Secret;

/// Parses one independent fixture.
fn parse(bytes: &[u8]) -> ParsedSegment {
    parse_message(bytes).expect("valid wire fixture").remove(0)
}

/// Checks that decoding and writing preserve field positions and framing.
fn round_trip<T>(bytes: &[u8])
where
    T: SegmentPayload + std::fmt::Debug,
{
    let s = parse(bytes);
    let payload = s.decode_as::<T>().expect("valid payload");
    assert!(!format!("{payload:?}").contains("private"));
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(s.seg_num(), s.reference(), &payload)
        .expect("valid payload and header");
    assert_eq!(out, bytes);
}

/// Checks wire round trips for each archived layout.
#[test]
fn archived_layouts_match_independent_fixtures() {
    round_trip::<Hktan1>(b"HKTAN:7:1+1+@3@\x00'+++list+J+private?+info'");
    round_trip::<Hktan1>(b"HKTAN:7:1+3++ref'");
    round_trip::<Hktan1>(b"HKTAN:7:1+4'");
    round_trip::<Hktan2>(b"HKTAN:7:2+1+++list+J++12+alpha:bravo'");
    round_trip::<Hktan2>(b"HKTAN:7:2+1+++list+J++12+alpha::bravo'");
    round_trip::<Hktan3>(b"HKTAN:7:3+2++private-ref++N+J+++reader'");
    round_trip::<Hktan4>(b"HKTAN:7:4+1++++N++DE02120300000000202051:BYLADEM1001+1+arg+reader'");
    round_trip::<Hktan5>(b"HKTAN:7:5+1+HKCCS+DE02120300000000202051:BYLADEM1001+@2@\x00\xff+private-ref+list+N++DE02120300000000202051:BYLADEM1001+1+x:y+reader'");
    round_trip::<Hitan1>(b"HITAN:9:1:7+1+@1@'+ref+private challenge+20240229:235959+list+extra'");
    round_trip::<Hitan2>(b"HITAN:9:2:7+2++private-ref++++compare'");
    round_trip::<Hitan3>(b"HITAN:9:3:7+3++ref+private challenge++list++reader'");
    round_trip::<Hitan4>(
        b"HITAN:9:4:7+4++ref+private challenge+@4@\x00'+:+20240229:235959+list++reader'",
    );
    round_trip::<Hitan5>(b"HITAN:9:5:7+2++private-ref+++20250101:010203+list+compare+reader'");
}

/// Requires a payload error rather than a layout mismatch.
fn invalid_body<T: SegmentPayload>(bytes: &[u8]) {
    assert!(
        matches!(parse(bytes).decode_as::<T>(), Err(DecodeError::Payload(_))),
        "{bytes:?}"
    );
}

/// Requires a header policy error for an otherwise valid layout and body.
fn invalid_reference<T: SegmentPayload>(bytes: &[u8]) {
    assert!(
        matches!(
            parse(bytes).decode_as::<T>(),
            Err(DecodeError::Payload(finster::serde::Error::Invalid(_)))
        ),
        "{bytes:?}"
    );
}

/// Checks header references and the version-specific Latin-1 challenge bound.
fn check_version<Request, Response>(limit: usize)
where
    Request: SegmentPayload,
    Response: SegmentPayload + std::fmt::Debug,
{
    let version = Request::VERSION;
    invalid_reference::<Request>(format!("HKTAN:7:{version}:1+4'").as_bytes());
    invalid_reference::<Response>(format!("HITAN:9:{version}+2++order'").as_bytes());
    let mut bytes = format!("HITAN:2:{version}:1+1+++").into_bytes();
    bytes.extend(std::iter::repeat_n(0xe4, limit));
    bytes.push(b'\'');
    round_trip::<Response>(&bytes);
    bytes.insert(bytes.len() - 1, 0xe4);
    invalid_body::<Response>(&bytes);
}

/// Exercises the reference and challenge length checks for all archived versions.
#[test]
fn reference_and_challenge_limits_follow_the_segment_version() {
    check_version::<Hktan1, Hitan1>(256);
    check_version::<Hktan2, Hitan2>(999);
    check_version::<Hktan3, Hitan3>(999);
    check_version::<Hktan4, Hitan4>(2048);
    check_version::<Hktan5, Hitan5>(2048);
}

/// Verifies concrete entry points reject the wrong header before reading fields.
#[test]
fn concrete_decoders_check_identifier_and_version() {
    let request = parse(b"HKTAN:7:2+4'");
    let response = parse(b"HITAN:8:1:7+1+++challenge'");
    for segment in [request, response] {
        assert!(matches!(
            segment.decode_as::<Hktan1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
        assert!(matches!(
            segment.decode_as::<Hitan2>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// Validates modified payloads on write.
#[test]
fn writer_rejects_fields_for_the_wrong_process() {
    let mut request = parse(b"HKTAN:3:3+2++private-ref++N+J+++reader'")
        .decode_as::<Hktan3>()
        .expect("request");
    assert_eq!(request.cancel, Some(true));
    assert_eq!(
        request
            .order_reference
            .as_ref()
            .expect("reference")
            .reveal(),
        "private-ref"
    );
    request.process = 3;
    let mut response = parse(b"HITAN:4:2:3+2++ref++++compare'")
        .decode_as::<Hitan2>()
        .expect("response");
    assert_eq!(
        response.ben.as_ref().expect("confirmation code").reveal(),
        "compare"
    );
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

/// Checks structural, version-specific and process-dependent exclusions.
#[test]
fn rejects_mismatched_archived_fields() {
    invalid_body::<Hktan1>(b"HKTAN:1:1+1+private+++J'");
    invalid_body::<Hktan1>(b"HKTAN:1:1+1++ref++N'");
    invalid_body::<Hktan1>(b"HKTAN:1:1+3++ref++N'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+2++ref++N++1'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+2++ref++N+1'");
    invalid_body::<Hktan2>(b"HKTAN:1:2+2++ref++N+++x+reader'");
    invalid_reference::<Hktan3>(b"HKTAN:2:3:1+4'");
    invalid_body::<Hktan3>(b"HKTAN:1:3+@1@4'");
    invalid_body::<Hktan4>(b"HKTAN:1:4+1++++N+++01'");
    invalid_body::<Hktan5>(b"HKTAN:1:5+1+++++++N'");
    invalid_body::<Hitan1>(b"HITAN:2:1:1+1+++challenge+++x:y'");
    invalid_body::<Hitan2>(b"HITAN:2:2:1+1+++challenge+++compare'");
    invalid_body::<Hitan3>(b"HITAN:2:3:1+2++'");
    invalid_body::<Hitan4>(b"HITAN:2:4:1+4++ref+challenge+@0@'");
    invalid_body::<Hitan4>(b"HITAN:2:4:1+4++ref+challenge++20230229:123456'");
    invalid_body::<Hitan5>(b"HITAN:2:5:1+S++ref'");
    invalid_body::<Hitan5>(b"HITAN:2:5:1+4++ref+challenge++20240101'");
}
