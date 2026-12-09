//! Independent wire vectors for HBCI B.5, PIN/TAN B.9 and Secoder C.2.8.

use std::fmt::Debug;

use finster::{
    parse_message,
    security::{
        SecurityError,
        envelope::{Authentication, Hnsha2, Hnshk4, Hnvsd1, Hnvsk3},
    },
    segments::{DecodeError, Segment, SegmentPayload},
    serde::ser::to_body,
    wire::{MAX_BINARY_LENGTH, writer::MessageWriter},
};
use sec::Secret;
use serde::{Serialize, de::DeserializeOwned};

/// Parses exactly one wire segment and performs envelope schema validation.
fn read<T>(bytes: &[u8]) -> Result<T, DecodeError<SecurityError>>
where
    T: SegmentPayload<DecodeError = SecurityError> + DeserializeOwned + Debug + Eq,
{
    let segments = parse_message(bytes).expect("lexically valid fixture");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment")
    };
    let legacy = segment.decode_as::<T>();
    let derived = segment.decode_serde_as::<T>();
    assert_eq!(legacy.as_ref().ok(), derived.as_ref().ok());
    legacy
}

/// Checks that a decoded payload reproduces the independent wire fixture.
fn check_write<T: SegmentPayload + Serialize>(payload: T, number: u16, expected: &[u8]) {
    let body_start = expected
        .iter()
        .position(|&b| b == b'+')
        .expect("nonempty fixture body");
    assert_eq!(
        to_body(&payload).expect("serialize supported body"),
        &expected[body_start..expected.len() - 1]
    );
    let mut output = Vec::new();
    Segment::new(number, payload)
        .write_to(&mut MessageWriter::new(&mut output))
        .expect("write supported segment");
    assert_eq!(output, expected);
}

/// Checks PIN/TAN quoting, Latin-1 text and opaque binary framing against
/// literal bytes rather than constructing the decoder input with the writer.
#[test]
fn decodes_and_writes_authentication_and_data() {
    for bytes in [
        b"HNSHA:7:2+R?+7'".as_slice(),
        b"HNSHA:7:2+R?+7++p?:\xfcN'",
        b"HNSHA:7:2+R?+7++p?:\xfcN:T?@N'",
        b"HNSHA:7:2+R?+7+@6@\0\xff:'?+'",
    ] {
        let trailer = read::<Hnsha2>(bytes).expect("decode literal");
        assert_eq!(trailer.control_reference, "R+7");
        match &trailer.authentication {
            Authentication::NoInlineAuthentication => assert_eq!(bytes, b"HNSHA:7:2+R?+7'"),
            Authentication::Signature(value) => assert_eq!(value.reveal(), b"\0\xff:'?+"),
            Authentication::PinTan(value) => {
                assert_eq!(value.pin.reveal(), "p:\u{fc}N");
                assert_eq!(
                    value.tan.as_ref().map(|t| t.reveal().as_str()),
                    bytes.contains(&b'@').then_some("T@N")
                );
            }
        }
        check_write(trailer, 7, bytes);
    }
    let bytes = b"HNVSD:999:1+@6@\0\xff:'?+'";
    let container = read::<Hnvsd1>(bytes).expect("data container");
    assert_eq!(container.data.reveal(), b"\0\xff:'?+");
    check_write(container, 999, bytes);
}

/// Checks both two-step PIN/TAN header layouts.
#[test]
fn decodes_and_writes_two_step_headers() {
    let signature = b"HNSHK:2:4+PIN:2+942+R42+1+1+1::S1+42+1:20240229:010203+1:999:1+6:10:16+280:10020030:Alice:S:0:0'";
    let encryption = b"HNVSK:998:3+PIN:2+998+1+1::S1+1:20240229:010203+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:Alice:V:0:0+0'";
    let signing = read::<Hnshk4>(signature).expect("signature header");
    assert_eq!(signing.profile.version, 2);
    assert_eq!(signing.function, "942");
    check_write(signing, 2, signature);
    let cipher = read::<Hnvsk3>(encryption).expect("encryption header");
    assert_eq!(cipher.profile.version, 2);
    assert_eq!(cipher.function, "998");
    check_write(cipher, 998, encryption);
}

/// The signature schema accepts empty optional slots but emits the short form.
#[test]
fn canonicalizes_absent_signature_fields() {
    let canonical = b"HNSHK:2:4+RAH:7+1+A+1+3+2+0+1+1:6:1+6:10:19+040::Alice:D:0:1'";
    let explicit = b"HNSHK:2:4+RAH:7+1+A+1+3+2::+0+1::+1:6:1:+6:10:19+040::Alice:D:0:1+'";
    let header = read::<Hnshk4>(explicit).expect("optional fields explicitly omitted");
    check_write(header, 2, canonical);
}

/// The profile, key use and procedure in a header must be mutually consistent
/// even when parsing the segment without dialog state.
#[test]
fn rejects_contradictory_header_fields_on_read_and_write() {
    let signature = "HNSHK:2:4+PIN:2+942+R42+1+1+1::S1+42+1:20240229:010203+1:999:1+6:10:16+280:10020030:Alice:S:0:0'";
    for (from, to) in [
        ("PIN:2", "PIN:1"),
        ("942", "998"),
        ("+1+1::S1", "+2+1::S1"),
        ("1::S1", "1:@1@x:S1"),
        ("1::S1", "1"),
        (":S:0:0", ":V:0:0"),
        ("+1:2024", "+6:2024"),
        ("'", "+3:@1@x'"),
    ] {
        assert!(read::<Hnshk4>(signature.replace(from, to).as_bytes()).is_err());
    }
    let mut header = read::<Hnshk4>(signature.as_bytes()).expect("two-step header");
    header.function = "999".into();
    assert!(to_body(&header).is_err());
    let mut out = b"prefix".to_vec();
    assert!(
        Segment::new(2, header)
            .write_to(&mut MessageWriter::new(&mut out))
            .is_err()
    );
    assert_eq!(out, b"prefix");
}

/// HBCI D and Secoder C.2.6/C.2.10 forbid values after the hash parameter
/// identifier and IV identifier, even when binary framing is valid.
#[test]
fn rejects_explicit_hash_parameters_and_ivs() {
    let signature = "HNSHK:2:4+RAH:9+2+REF+1+1+1:@3@CID:system+1+1:20240229:010203+1:6:1+6:10:19+280:10020030:Alice:S:0:0'";
    let encryption = "HNVSK:998:3+RAH:9+4+1+1:@3@CID:system+1:20240229:010203+2:18:14:@3@key:6:1+280:10020030:Alice:V:0:0+0'";
    for (wire, algorithm) in [(signature, "+1:6:1"), (encryption, "+2:18:14:@3@key:6:1")] {
        let secoder = wire
            .replace("RAH:9+2+", "RAH:9+811+")
            .replace("RAH:9+4+", "RAH:9+811+");
        for header in [wire, secoder.as_str()] {
            let malformed = header.replace(algorithm, &format!("{algorithm}:@1@x"));
            if wire == signature {
                read::<Hnshk4>(header.as_bytes()).expect("implicit hash parameter");
                assert!(read::<Hnshk4>(malformed.as_bytes()).is_err());
            } else {
                read::<Hnvsk3>(header.as_bytes()).expect("implicit IV");
                assert!(read::<Hnvsk3>(malformed.as_bytes()).is_err());
            }
        }
    }
}

/// Distinguishes empty placeholder groups from zero-length binary fields.
#[test]
fn rejects_malformed_trailers_and_containers() {
    for bytes in [
        b"HNSHA:7:1+R++pin'".as_slice(),
        b"HKABC:7:2+R++pin'",
        b"HNSHA:7:2:1+R++pin'",
        b"HNSHA:7:2+0++pin'",
        b"HNSHA:7:2'",
        b"HNSHA:7:2+0'",
        b"HNSHA:7:2+R+'",
        b"HNSHA:7:2+R+@0@'",
        b"HNSHA:7:2+R++'",
        b"HNSHA:7:2+R+@1@x+pin'",
        b"HNSHA:7:2+R+@0@+pin'",
        b"HNSHA:7:2+R+text'",
        b"HNSHA:7:2+R++:tan'",
        b"HNSHA:7:2+R++@3@pin'",
        b"HNSHA:7:2+R++pin:tan:extra'",
    ] {
        assert!(read::<Hnsha2>(bytes).is_err());
    }
    for bytes in [
        b"HNVSD:998:1+@1@x'".as_slice(),
        b"HNVSD:999:1+x'",
        b"HNVSD:999:1+@0@'",
        b"HNVSD:999:1+@1@x:extra'",
        b"HNVSD:999:1+@1@x+extra'",
    ] {
        assert!(read::<Hnvsd1>(bytes).is_err());
    }
    for (prefix, size) in [("HNSHA:7:2+R++", 100), ("HNSHA:7:2+R+@513@", 513)] {
        assert!(read::<Hnsha2>(format!("{prefix}{}'", "x".repeat(size)).as_bytes()).is_err());
    }
}

/// Rejects container lengths which would exceed the lexer limit, without
/// modifying an existing message.
#[test]
fn rejects_oversized_container_on_write() {
    let payload = Hnvsd1 {
        data: Secret::new(vec![0; MAX_BINARY_LENGTH + 1]),
    };
    assert!(to_body(&payload).is_err());
    let envelope = Segment::new(999, payload);
    let mut output = b"prefix'".to_vec();
    assert!(
        envelope
            .write_to(&mut MessageWriter::new(&mut output))
            .is_err()
    );
    assert_eq!(output, b"prefix'");
}

/// Confirms writer rollback after a partially emitted trailer and ensures
/// neither payload debug rendering nor validation errors display credentials.
#[test]
fn rejects_invalid_mutations_without_disclosing_credentials() {
    let mut envelope =
        read::<Hnsha2>(b"HNSHA:7:2+R++private-pin:private-tan'").expect("decode credentials");
    let Authentication::PinTan(signature) = &mut envelope.authentication else {
        panic!("expected PIN/TAN")
    };
    assert!(!format!("{signature:?}").contains("private"));
    signature.tan = Some(Secret::new("bad\nprivate-tan".into()));
    assert!(!format!("{envelope:?}").contains("private"));
    let err = to_body(&envelope).expect_err("invalid TAN");
    assert!(!format!("{err:?}").contains("private"));
    let mut output = b"prefix'".to_vec();
    let err = Segment::new(7, envelope)
        .write_to(&mut MessageWriter::new(&mut output))
        .expect_err("invalid TAN");
    assert!(!format!("{err:?}").contains("private"));
    assert_eq!(output, b"prefix'");
}
