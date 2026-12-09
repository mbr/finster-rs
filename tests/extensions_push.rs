//! Checks push registration semantics and segment-local limits.

#[path = "extensions/fixture.rs"]
mod fixture;

use finster::{
    segments::{
        SegmentPayload,
        hi::{Hipua1, Hipur1, Hipurs1},
        hk::{Hkprl1, Hkpua1, Hkpur1},
    },
    wire::writer::MessageWriter,
};
use fixture::parsed;

/// Checks that invalid fields are rejected without printing their values.
#[track_caller]
fn invalid<T: SegmentPayload>(wire: &[u8]) {
    assert!(
        parsed(wire).decode_as::<T>().is_err(),
        "accepted invalid push segment"
    );
}

/// Distinguishes registration updates from deregistration without exposing tokens.
#[test]
fn registration_state_and_token_redaction() {
    let sentinel = "invented-push-sentinel";
    let reply = parsed(format!("HIPUA:4:1+{sentinel}++INFO'").as_bytes())
        .decode_as::<Hipua1>()
        .expect("registration without expiry");
    let Hipua1::Registered(registered) = &reply else {
        panic!("missing registration");
    };
    assert!(registered.expiry.is_none());
    assert!(registered.token.reveal() == sentinel);
    assert!(!format!("{reply:?}").contains(sentinel));

    let change = parsed(format!("HKPUA:4:1+{sentinel}++++Office'").as_bytes())
        .decode_as::<Hkpua1>()
        .expect("remove all services");
    assert!(change.services.is_empty());
    assert!(change.token.reveal() == sentinel);
    assert!(!format!("{change:?}").contains(sentinel));
    assert!(matches!(
        parsed(b"HIPUA:4:1:3+++'").decode_as::<Hipua1>(),
        Ok(Hipua1::Deregistered)
    ));
    for wire in [
        b"HIPUA:4:1+t'".as_slice(),
        b"HIPUA:4:1++20280101'",
        b"HIPUA:4:1+++INFO'",
    ] {
        invalid::<Hipua1>(wire);
    }
    invalid::<Hkpua1>(b"HKPUA:4:1+t+A+B+C++INFO'");
    invalid::<Hkprl1>(format!("HKPRL:4:1+{}'", "x".repeat(33)).as_bytes());
}

/// Checks the optional expiry group and the required registration fields.
#[test]
fn registration_validation() {
    for wire in [
        b"HIPUR:4:1+t+20280229:010101:X+INFO'".as_slice(),
        b"HIPUR:4:1+t+@8@20280229+INFO'",
        b"HIPUR:4:1+t+@0@+INFO'",
        b"HIPUR:4:1+@1@t++INFO'",
        b"HIPUR:4:1+t++INFO:HKISS'",
        b"HIPUR:4:1+t++LONGER'",
        b"HIPUR:4:1+t++'",
    ] {
        invalid::<Hipur1>(wire);
    }
    for wire in [
        b"HKPUR:4:1+A+B+C+D'".as_slice(),
        b"HKPUR:4:1+A+B+C+D+INFO++INFO'",
        b"HKPUR:4:1+A+B+C+D+HKTAN'",
        b"HKPUR:4:1+A+B+C+D+@4@INFO'",
        b"HKPUR:4:1+ A+B+C+D+INFO'",
    ] {
        invalid::<Hkpur1>(wire);
    }
}

/// Checks endpoint, delay, user-ID flag and the intra-group service tail.
#[test]
fn push_connection_parameters() {
    let bpd = parsed(b"HIPURS:4:1+1+1+1+https?://endpoint:99:N:HKISS:INFO::'")
        .decode_as::<Hipurs1>()
        .expect("unshortened registration parameters");
    assert_eq!(bpd.services, ["HKISS", "INFO"]);
    assert_eq!(bpd.polling_delay, 99);
    assert!(!bpd.use_user_id);
    for params in [
        "endpoint:1:J",
        "ws?://e:1:J",
        "wss?://e:0:J",
        "wss?://e:01:J",
        "wss?://e:100:J",
        "wss?://e:9:1",
        "wss?://e:1:J::INFO",
        "wss?://e:1:J:@4@INFO",
        "wss?://e:1:J+INFO",
    ] {
        invalid::<Hipurs1>(format!("HIPURS:4:1+1+1+1+{params}'").as_bytes());
    }
}

/// Counts omitted service slots toward the limit and trims outbound fields.
#[test]
fn registration_service_bounds() {
    let mut request = parsed(b"HKPUR:4:1+A+1+B+C+INFO++'")
        .decode_as::<Hkpur1>()
        .expect("unshortened service tail");
    assert_eq!(request.services, ["INFO"]);
    request.services = vec!["INFO".into(); 99];
    request.product.name = " A ".into();
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    writer
        .write_payload(4, None, &request)
        .expect("99 services allowed");
    request.services.push("INFO".into());
    assert!(writer.write_payload(4, None, &request).is_err());
    let prefix = format!("HKPUR:4:1+A+1+B+C{}", "+INFO".repeat(99));
    assert_eq!(bytes, format!("{prefix}'").as_bytes());
    invalid::<Hkpur1>(format!("{prefix}+'").as_bytes());
    invalid::<Hkpur1>(format!("{prefix}+INFO'").as_bytes());
}
