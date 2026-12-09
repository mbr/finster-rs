//! Independent wire examples for the PIN administration codecs.

use finster::{
    field::job::{JobParameters, SecurityClass},
    parse_message,
    security::{
        Body, SecurityError,
        pintan::{Payload, PinOperation, decode, generator, sync, usage},
        try_decode,
    },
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
    Payload::ChangePin(Some(Secret::new("x+y:z?ä".into())))
        .write_to(3, None, &mut msg)
        .expect("PIN change");
    Payload::ChangePin(None)
        .write_to(4, None, &mut msg)
        .expect("omitted PIN");
    Payload::LockPin.write_to(5, None, &mut msg).expect("lock");
    Payload::UnlockPin
        .write_to(6, None, &mut msg)
        .expect("unlock");
    let fixture = b"HKPAE:3:1+x?+y?:z??\xe4'HKPAE:4:1'HKPSP:5:1'HKPSA:6:1'";
    assert_eq!(bytes, fixture);
    let segments = parse_message(fixture).expect("orders");
    assert!(
        matches!(decode(&segments[0]), Ok(Payload::ChangePin(Some(pin))) if pin.reveal() == "x+y:z?ä")
    );
    assert!(matches!(decode(&segments[1]), Ok(Payload::ChangePin(None))));
    assert!(matches!(decode(&segments[2]), Ok(Payload::LockPin)));
    assert!(matches!(decode(&segments[3]), Ok(Payload::UnlockPin)));
    assert!(matches!(
        decode(&segment(b"HKPAE:1:1+'")),
        Ok(Payload::ChangePin(None))
    ));
}

/// Verifies each parameter identifier, its numeric limits, and its reference.
#[test]
fn pin_parameters() {
    let header =
        JobParameters::new(999, 3, SecurityClass::CertifiedNonRepudiation).expect("valid limits");
    for (op, fixture) in [
        (PinOperation::Change, b"HIPAES:4:1:2+999+3+4'"),
        (PinOperation::Lock, b"HIPSPS:4:1:2+999+3+4'"),
        (PinOperation::Unlock, b"HIPSAS:4:1:2+999+3+4'"),
    ] {
        let mut bytes = vec![];
        Payload::PinParameters(op, header)
            .write_to(4, Some(2), &mut MessageWriter::new(&mut bytes))
            .expect("write parameters");
        assert_eq!(&bytes, fixture);
        assert!(
            matches!(decode(&segment(fixture)), Ok(Payload::PinParameters(operation, fields)) if operation == op && fields == header)
        );
    }
}

/// Checks the format table's reference requirement in both codec directions.
#[test]
fn security_dispatch_matches_the_wire_catalog() {
    for (kind, versions, reference, body) in [
        ("HKPAE", 1..=1, None, "+new"),
        ("HKPSP", 1..=1, None, ""),
        ("HKPSA", 1..=1, None, ""),
        ("HIPAES", 1..=1, Some(2), "+1+1+1"),
        ("HIPSPS", 1..=1, Some(2), "+1+1+2"),
        ("HIPSAS", 1..=1, Some(2), "+1+1+3"),
        ("HKTAU", 1..=3, None, "+G+card"),
        ("HITAUS", 1..=1, Some(2), "+1+1+1+N:N:N"),
        ("HITAUS", 2..=2, Some(2), "+1+1+1+N:N:N:N"),
        ("HITAUS", 3..=3, Some(2), "+1+1+1+N:N:N:N:N"),
        ("HKTSY", 1..=1, None, "+0+tan"),
        ("HITSYS", 1..=1, Some(2), "+1+1+1+N:N"),
        ("HKTAZ", 1..=2, None, ""),
        ("HITAZ", 1..=2, Some(2), "+A+list"),
        ("HITAZS", 1..=2, Some(2), "+1+1+1"),
    ] {
        for version in versions {
            let with_reference = format!("{kind}:3:{version}:2{body}'");
            let without_reference = format!("{kind}:3:{version}{body}'");
            let (fixture, invalid, wrong_ref) = match reference {
                Some(_) => (with_reference, without_reference, None),
                None => (without_reference, with_reference, Some(2)),
            };
            let Some(Body::PinTan(payload)) =
                try_decode(&segment(fixture.as_bytes())).expect("valid body")
            else {
                panic!("missing {kind} v{version} codec");
            };
            let mut out = vec![];
            payload
                .write_to(3, reference, &mut MessageWriter::new(&mut out))
                .expect("write dispatched body");
            assert_eq!(out, fixture.as_bytes());

            let invalid = segment(invalid.as_bytes());
            let expected = Err(SecurityError::Field("segment reference"));
            assert_eq!(
                try_decode(&invalid).map(|_| ()),
                expected,
                "{kind} v{version}"
            );
            let direct = match &*payload {
                Payload::Registration(_) => generator::decode(&invalid).map(|_| ()),
                Payload::Synchronization(_) => sync::decode(&invalid).map(|_| ()),
                Payload::Usage(_) => usage::decode(&invalid).map(|_| ()),
                _ => decode(&invalid).map(|_| ()),
            };
            assert_eq!(direct, expected, "{kind} v{version}");
            let msg = &mut MessageWriter::new(&mut out);
            let result = match &*payload {
                Payload::Registration(p) => p.write_to(3, wrong_ref, msg),
                Payload::Synchronization(p) => p.write_to(3, wrong_ref, msg),
                Payload::Usage(p) => p.write_to(3, wrong_ref, msg),
                p => p.write_to(3, wrong_ref, msg),
            };
            assert_eq!(result, expected, "{kind} v{version}");
            assert_eq!(out, fixture.as_bytes(), "failed write changed buffer");
        }
    }
}

/// Rejects malformed, binary-tagged and out-of-scope bodies.
#[test]
fn invalid_pin_bodies() {
    for fixture in [
        b"HKPAE:3:1+@4@1234'".as_slice(),
        b"HKPAE:3:1+@0@'",
        b"HKPAE:3:1+x:y'",
        b"HKPAE:3:1+x+y'",
        b"HKPAE:3:1+\x00'",
        b"HKPSA:3:1+x'",
        b"HKPSP:3:1+x'",
        b"HIPAES:3:1:2+1+4+1'",
        b"HIPSAS:3:1:2+1000+0+0'",
        b"HIPSPS:3:1:2+1+0+5'",
        b"HIPSPS:3:1:2+1+0'",
        b"HIPAES:3:1:2+1+0+4+x'",
        b"HIPSPS:3:1:2+01+0+1'",
        b"HIPSAS:3:1:2+2:1+0+1'",
    ] {
        assert!(matches!(
            decode(&segment(fixture)),
            Err(SecurityError::Field(_))
        ));
    }
    let too_long = format!("HKPAE:1:1+{}'", "x".repeat(100));
    assert!(decode(&segment(too_long.as_bytes())).is_err());
    for fixture in [
        b"HKPAE:1:2'".as_slice(),
        b"HKTAN:1:7'",
        b"HITAN:1:7'",
        b"HITANS:1:7'",
        b"HIPINS:1:1'",
    ] {
        assert!(matches!(
            decode(&segment(fixture)),
            Err(SecurityError::Unsupported)
        ));
    }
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
        let order = Payload::ChangePin(Some(Secret::new(pin)));
        let result = order.write_to(2, None, &mut MessageWriter::new(&mut bytes));
        let err = result.expect_err("invalid PIN");
        assert!(!format!("{err:?}").contains("secret"));
        assert_eq!(&bytes, b"HKPSP:1:1'");
    }
}
