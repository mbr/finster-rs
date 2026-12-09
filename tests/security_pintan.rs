//! Independent wire examples for the PIN administration codecs.

use finster::{
    field::job::{JobParameters, SecurityClass},
    parse_message,
    security::pintan::{
        Hipaes1, Hipsas1, Hipsps1, Hitaus1, Hitaus2, Hitaus3, Hitaz1, Hitaz2, Hitazs1, Hitazs2,
        Hitsys1, Hkpae1, Hkpsa1, Hkpsp1, Hktau1, Hktau2, Hktau3, Hktaz1, Hktaz2, Hktsy1,
    },
    segments::{DecodeError, Segment, SegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};
use sec::Secret;

/// Parses one standalone segment, retaining the original binary framing.
fn segment(bytes: &[u8]) -> ParsedSegment {
    parse_message(bytes)
        .expect("lex fixture")
        .pop()
        .expect("segment")
}

/// Checks PIN management requests against the layouts in PIN/TAN C.1-C.2.
#[test]
fn pin_orders() {
    let mut bytes = vec![];
    let mut msg = MessageWriter::new(&mut bytes);
    Segment::new(
        3,
        Hkpae1 {
            pin: Some(Secret::new("x+y:z?ä".into())),
        },
    )
    .write_to(&mut msg)
    .expect("PIN change");
    Segment::new(4, Hkpae1 { pin: None })
        .write_to(&mut msg)
        .expect("omitted PIN");
    Segment::new(5, Hkpsp1).write_to(&mut msg).expect("lock");
    Segment::new(6, Hkpsa1).write_to(&mut msg).expect("unlock");
    let fixture = b"HKPAE:3:1+x?+y?:z??\xe4'HKPAE:4:1'HKPSP:5:1'HKPSA:6:1'";
    assert_eq!(bytes, fixture);
    let segments = parse_message(fixture).expect("orders");
    let change = segments[0].decode_as::<Hkpae1>().expect("PIN change");
    assert_eq!(change.pin.expect("replacement PIN").reveal(), "x+y:z?ä");
    assert!(
        segments[1]
            .decode_as::<Hkpae1>()
            .expect("omitted PIN")
            .pin
            .is_none()
    );
    assert!(
        segment(b"HKPAE:1:1+'")
            .decode_as::<Hkpae1>()
            .expect("empty group")
            .pin
            .is_none()
    );
}

/// Checks reference requirements, exact identity and serialization for a payload.
fn check<T: SegmentPayload>(body: &str, reference: Option<u16>) {
    let kind = T::TYPE;
    let version = T::VERSION;
    let number = reference.unwrap_or(2);
    let with_reference = format!("{kind}:3:{version}:{number}{body}'");
    let without_reference = format!("{kind}:3:{version}{body}'");
    let (fixture, invalid) = if reference.is_some() {
        (with_reference, without_reference)
    } else {
        (without_reference, with_reference)
    };
    let parsed = segment(fixture.as_bytes());
    let value = parsed.decode_as::<T>().expect("valid body");
    assert!(matches!(
        segment(invalid.as_bytes()).decode_as::<T>(),
        Err(DecodeError::Payload(_))
    ));
    for wrong in [format!("{kind}:3:99'"), format!("HKXYZ:3:{version}'")] {
        assert!(matches!(
            segment(wrong.as_bytes()).decode_as::<T>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
    let mut out = Vec::new();
    let mut writer = MessageWriter::new(&mut out);
    let wrong_reference = if reference.is_some() { None } else { Some(2) };
    assert!(writer.write_payload(3, wrong_reference, &value).is_err());
    writer
        .write_payload(3, reference, &value)
        .expect("write payload");
    assert!(out == fixture.as_bytes());
}

/// Exercises each PIN/TAN payload with a minimal valid wire body.
#[test]
fn pin_payloads_round_trip() {
    check::<Hkpae1>("", None);
    check::<Hkpae1>("+new", None);
    check::<Hkpsp1>("", None);
    check::<Hkpsa1>("", None);
    check::<Hipaes1>("+999+3+4", Some(2));
    check::<Hipsps1>("+1+1+2", Some(2));
    check::<Hipsas1>("+1+1+3", Some(2));
    check::<Hktau1>("+G+card", None);
    check::<Hktau2>("+G+card", None);
    check::<Hktau3>("+G+card", None);
    check::<Hitaus1>("+1+1+1+N:N:N", Some(2));
    check::<Hitaus2>("+1+1+1+N:N:N:N", Some(2));
    check::<Hitaus3>("+1+1+1+N:N:N:N:N", Some(2));
    check::<Hktsy1>("+0+tan", None);
    check::<Hitsys1>("+1+1+1+N:N", Some(2));
    check::<Hktaz1>("", None);
    check::<Hktaz2>("", None);
    check::<Hitaz1>("+A+list", Some(2));
    check::<Hitaz2>("+A+list", Some(2));
    check::<Hitazs1>("+1+1+1", Some(2));
    check::<Hitazs2>("+1+1+1", Some(2));
    check::<Hktsy1>("+99999+x?:y++01", None);
    check::<Hktaz2>("++20240229", None);
    check::<Hitaz1>(
        "+A+list++100+2+99:fee?:refund:test?+tan:20240229:090807",
        Some(2),
    );
    check::<Hitaz2>("++++++7:::::::::::::123::246:+0", Some(2));
    let fields = segment(b"HIPAES:4:1:2+999+3+4'")
        .decode_as::<Hipaes1>()
        .expect("parameters");
    assert_eq!(
        fields.header,
        JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation).expect("valid limits")
    );
}

/// Requires a payload validation error rather than a layout mismatch.
fn rejects<T: SegmentPayload>(wire: &[u8]) {
    assert!(matches!(
        segment(wire).decode_as::<T>(),
        Err(DecodeError::Payload(_))
    ));
}

/// Rejects malformed and binary-tagged bodies.
#[test]
fn invalid_pin_bodies() {
    rejects::<Hkpae1>(b"HKPAE:3:1+@4@1234'");
    rejects::<Hkpae1>(b"HKPAE:3:1+@0@'");
    rejects::<Hkpae1>(b"HKPAE:3:1+x:y'");
    rejects::<Hkpae1>(b"HKPAE:3:1+x+y'");
    rejects::<Hkpae1>(b"HKPAE:3:1+\x00'");
    rejects::<Hkpsa1>(b"HKPSA:3:1+x'");
    rejects::<Hkpsp1>(b"HKPSP:3:1+x'");
    rejects::<Hipaes1>(b"HIPAES:3:1:2+1+4+1'");
    rejects::<Hipsas1>(b"HIPSAS:3:1:2+1000+0+0'");
    rejects::<Hipsps1>(b"HIPSPS:3:1:2+1+0+5'");
    rejects::<Hipsps1>(b"HIPSPS:3:1:2+1+0'");
    rejects::<Hipaes1>(b"HIPAES:3:1:2+1+0+4+x'");
    rejects::<Hipsps1>(b"HIPSPS:3:1:2+01+0+1'");
    rejects::<Hipsas1>(b"HIPSAS:3:1:2+2:1+0+1'");
    let too_long = format!("HKPAE:1:1+{}'", "x".repeat(100));
    rejects::<Hkpae1>(too_long.as_bytes());
}

/// Rejects invalid registration, synchronization and usage layouts.
#[test]
fn invalid_tan_administration_bodies() {
    rejects::<Hktau1>(b"HKTAU:3:1+M'");
    rejects::<Hktau2>(b"HKTAU:3:2+G+card+++123::246'");
    rejects::<Hktau3>(b"HKTAU:3:3+G+card++++20230229'");
    rejects::<Hitaus1>(b"HITAUS:3:1:2+1+1+4+J:N:J:J'");
    rejects::<Hitaus2>(b"HITAUS:3:2:2+1+1+4+J:N:J:J:01'");
    rejects::<Hitaus3>(b"HITAUS:3:3:2+1+1+4+J:N:J:N:J:11'");
    rejects::<Hktsy1>(b"HKTSY:3:1+100000+a'");
    rejects::<Hitsys1>(b"HITSYS:3:1:2+1+1+1+J:X'");
    rejects::<Hktaz1>(b"HKTAZ:3:1+20240101'");
    rejects::<Hktaz2>(b"HKTAZ:3:2+20230229'");
    rejects::<Hitaz1>(b"HITAZ:3:1:2+A+list++++0::123'");
    rejects::<Hitaz2>(b"HITAZ:3:2:2++++++7::::090000'");
    rejects::<Hitaz2>(b"HITAZ:3:2:2++++++7:::::::::::::123::246'");
    rejects::<Hitazs1>(b"HITAZS:3:1:2+1+4+0'");
    rejects::<Hitazs2>(b"HITAZS:3:2:2+1+0+0+1'");
}

/// Rejects unrepresentable new PINs without exposing or appending them.
#[test]
fn failed_change_is_atomic() {
    let mut bytes = b"HKPSP:1:1'".to_vec();
    for pin in [
        String::new(),
        "a".repeat(100),
        " leading-space".into(),
        "my\nsecret".into(),
    ] {
        let order = Segment::new(
            2,
            Hkpae1 {
                pin: Some(Secret::new(pin)),
            },
        );
        let err = order
            .write_to(&mut MessageWriter::new(&mut bytes))
            .expect_err("invalid PIN");
        assert!(!format!("{err:?}").contains("secret"));
        assert_eq!(&bytes, b"HKPSP:1:1'");
    }
}
