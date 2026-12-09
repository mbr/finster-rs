//! Checks both directions against hand-authored push service wire segments.

#[path = "extensions/fixture.rs"]
mod fixture;
use finster::{
    extensions::push::{
        Hiprb1, Hiprbs1, Hiprls1, Hipua1, Hipuas1, Hipur1, Hipurs1, Hkprb1, Hkprl1, Hkpua1, Hkpur1,
    },
    segments::{Segment, SegmentPayload},
    wire::writer::{MessageWriter, WriteError},
};
use fixture::parsed;

/// Decodes an original fixture and reproduces its exact escaped wire bytes.
fn fixture<T: SegmentPayload<DecodeError = WriteError>>(wire: &[u8], reference: Option<u16>) -> T {
    let payload = parsed(wire).decode_as::<T>().expect("valid push fixture");
    let mut bytes = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut bytes);
        let mut seg = match reference {
            Some(r) => writer.segment_with_reference(T::TYPE, 4, T::VERSION, r),
            None => writer.segment(T::TYPE, 4, T::VERSION),
        }
        .expect("valid header");
        payload.write(&mut seg).expect("valid payload");
    }
    assert_eq!(bytes, wire);
    payload
}

/// Covers the entire registration lifecycle and all supporting BPD segments.
#[test]
fn push_registration_and_product_management() {
    let reg = fixture::<Hkpur1>(
        b"HKPUR:4:1+Ledger?+Desk+2.3+M\xfcller+Office+HKISS+INFO'",
        None,
    );
    assert_eq!(reg.product.manufacturer, "M\u{fc}ller");
    assert_eq!(reg.services, ["HKISS", "INFO"]);
    let bpd = fixture::<Hipurs1>(
        b"HIPURS:4:1:2+3+1+2+wss?://bank.example/push:19:J:HKISS:INFO'",
        Some(2),
    );
    assert_eq!(bpd.services, reg.services);
    assert_eq!((bpd.use_user_id, bpd.polling_delay), (true, 19));
    let reply = fixture::<Hipur1>(b"HIPUR:4:1:3+key??9+20280229:135708+HKISS+INFO'", Some(3));
    assert_eq!(reply.token.reveal(), "key?9");
    assert_eq!(
        reply
            .expiry
            .expect("expiry")
            .time
            .expect("expiry time")
            .minute(),
        57
    );
    let change = fixture::<Hkpua1>(b"HKPUA:4:1+key??9++2.4++Office+HKISS'", None);
    assert_eq!(change.version.as_deref(), Some("2.4"));
    assert!(matches!(
        fixture::<Hipua1>(b"HIPUA:4:1:3+newkey+20290301+HKISS'", Some(3)),
        Hipua1::Registered(_)
    ));
    assert!(
        fixture::<Hipur1>(b"HIPUR:4:1:3+newkey++INFO'", Some(3))
            .expiry
            .is_none()
    );
    assert!(
        fixture::<Hkpua1>(b"HKPUA:4:1+newkey++++Office'", None)
            .services
            .is_empty()
    );
    assert!(matches!(
        fixture::<Hipua1>(b"HIPUA:4:1:3'", Some(3)),
        Hipua1::Deregistered
    ));
    fixture::<Hipuas1>(b"HIPUAS:4:1:2+2+0+1'", Some(2));
    assert!(fixture::<Hiprbs1>(b"HIPRBS:4:1:2+4+1+1+J'", Some(2)).allow_max_entries);
    assert_eq!(
        fixture::<Hkprb1>(b"HKPRB:4:1+10'", None).max_entries,
        Some(10)
    );
    assert_eq!(
        fixture::<Hkprb1>(b"HKPRB:4:1++resume?'4'", None)
            .continuation
            .as_deref(),
        Some("resume'4")
    );
    assert_eq!(
        fixture::<Hiprb1>(b"HIPRB:4:1:3+Ledger?+Desk+2.3+M\xfcller+Office'", Some(3)).product,
        reg.product
    );
    fixture::<Hkprl1>(b"HKPRL:4:1+Office'", None);
    fixture::<Hiprls1>(b"HIPRLS:4:1:2+1+1+2'", Some(2));
}

/// Rejects invalid timestamps, token conditions, formats and DEG shapes.
#[test]
fn rejects_malformed_push_segments() {
    for input in [
        b"HIPUR:4:1:3+T+20290229+INFO'".as_slice(),
        b"HIPUR:4:1:3+T+20280229:235960+INFO'",
        b"HIPUR:4:1:3+T+@8@20280229+INFO'",
        b"HIPUR:4:1:3+T+20280229:010101:X+INFO'",
        b"HIPUR:4:1:3+T+@0@+INFO'",
        b"HIPUR:4:1:3+T++INFO:HKISS'",
        b"HIPUR:4:1:3+T++'",
        b"HIPUR:4:1:3+T++LONGER'",
    ] {
        assert!(
            parsed(input).decode_as::<Hipur1>().is_err(),
            "accepted {input:?}"
        );
    }
    for input in [
        b"HIPUA:4:1:3+T'".as_slice(),
        b"HIPUA:4:1:3++20280101'",
        b"HIPUA:4:1:3+++INFO'",
    ] {
        assert!(parsed(input).decode_as::<Hipua1>().is_err());
    }
    for input in [
        b"HIPURS:4:1:3+3+0+1+wss?://bank.example:0:J'".as_slice(),
        b"HIPURS:4:1:3+3+0+1+wss?://bank.example:100:J'",
        b"HIPURS:4:1:3+3+0+1+wss?://bank.example:9:1'",
        b"HIPURS:4:1:3+3+0+1+wss?://bank.example:9:J:@4@INFO'",
        b"HIPURS:4:1:3+3+0+1+wss?://bank.example:9:J+INFO'",
        b"HIPURS:4:1:3+3+0+1+bank.example:9:J'",
    ] {
        assert!(parsed(input).decode_as::<Hipurs1>().is_err());
    }
    assert!(
        parsed(b"HKPUR:4:1+A+B+C+D+HKTAN'")
            .decode_as::<Hkpur1>()
            .is_err()
    );
    assert!(parsed(b"HKPUR:4:1+A+B+C+D'").decode_as::<Hkpur1>().is_err());
    assert!(
        parsed(b"HKPUA:4:1+T+A+B+C++INFO'")
            .decode_as::<Hkpua1>()
            .is_err()
    );
    for input in [
        b"HKPRB:4:1+0'".as_slice(),
        b"HKPRB:4:1+0001'",
        b"HKPRB:4:1+10000'",
    ] {
        assert!(parsed(input).decode_as::<Hkprb1>().is_err());
    }
    assert!(
        parsed(b"HIPRB:4:1:3+A+1+B+C+D'")
            .decode_as::<Hiprb1>()
            .is_err()
    );
    assert!(
        parsed(b"HIPRBS:4:1:3+1+0+1+J:N'")
            .decode_as::<Hiprbs1>()
            .is_err()
    );
    assert!(parsed(b"HKPRL:4:2+Office'").decode_as::<Hkprl1>().is_err());
}

/// Accepts optional tails left unshortened under Formals H.1.5.
#[test]
fn unshortened_service_lists() {
    assert!(matches!(
        parsed(b"HIPUA:4:1:3+++'").decode_as::<Hipua1>(),
        Ok(Hipua1::Deregistered)
    ));
    let bpd = parsed(b"HIPURS:4:1:3+1+1+1+https?://bank.example:1:N::'")
        .decode_as::<Hipurs1>()
        .expect("empty tail of registration parameters");
    assert!(bpd.services.is_empty());
    let request = parsed(b"HKPUR:4:1+A+B+C+D+INFO++'")
        .decode_as::<Hkpur1>()
        .expect("unshortened tail");
    assert_eq!(request.services, ["INFO"]);
}

/// Confirms the repetition limit and verifies failed writes are atomic.
#[test]
fn service_bounds_apply_to_writes_and_reads() {
    let mut request = parsed(b"HKPUR:4:1+A+1+B+C+INFO'")
        .decode_as::<Hkpur1>()
        .expect("valid request");
    request.services = vec!["INFO".into(); 99];
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    Segment::new(4, request.clone())
        .write_to(&mut writer)
        .expect("99 services allowed");
    let valid = writer.into_inner().clone();
    let mut overflow = valid.clone();
    overflow.pop();
    overflow.extend_from_slice(b"+INFO'");
    assert!(parsed(&overflow).decode_as::<Hkpur1>().is_err());
    request.services.push("INFO".into());
    assert!(
        Segment::new(5, request)
            .write_to(&mut MessageWriter::new(&mut bytes))
            .is_err()
    );
    assert_eq!(bytes, valid);
}
