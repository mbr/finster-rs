//! Independent wire vectors for HBCI B.5, PIN/TAN B.9 and Secoder C.2.8.

use finster::{
    parse_message,
    security::envelope::{Authentication, Envelope, decode},
    wire::{MAX_BINARY_LENGTH, writer::MessageWriter},
};
use sec::Secret;

/// Parses exactly one wire segment and performs envelope schema validation.
fn read(bytes: &[u8]) -> Result<Envelope, finster::security::SecurityError> {
    let segments = parse_message(bytes).expect("lexically valid fixture");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment")
    };
    decode(segment)
}

/// Checks PIN/TAN quoting, Latin-1 text and opaque binary framing against
/// literal bytes rather than constructing the decoder input with the writer.
#[test]
fn decodes_and_writes_authentication_and_data() {
    let vectors: &[(&[u8], u16)] = &[
        (b"HNSHA:7:2+R?+7'", 7),
        (b"HNSHA:7:2+R?+7++p?:\xfcN'", 7),
        (b"HNSHA:7:2+R?+7++p?:\xfcN:T?@N'", 7),
        (b"HNSHA:7:2+R?+7+@6@\0\xff:'?+'", 7),
        (b"HNVSD:999:1+@6@\0\xff:'?+'", 999),
    ];
    for &(bytes, number) in vectors {
        let envelope = read(bytes).expect("decode literal");
        match &envelope {
            Envelope::SignatureTrailer {
                control_reference,
                authentication,
            } => {
                assert_eq!(control_reference, "R+7");
                match authentication {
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
            }
            Envelope::Data(data) => assert_eq!(data.reveal(), b"\0\xff:'?+"),
            _ => panic!("unexpected header"),
        }
        let mut output = Vec::new();
        envelope
            .write_to(number, &mut MessageWriter::new(&mut output))
            .expect("write supported segment");
        assert_eq!(output, bytes);
    }
}

/// Dispatches both two-step PIN/TAN headers through the public envelope API.
#[test]
fn decodes_and_writes_two_step_headers() {
    let signature = b"HNSHK:2:4+PIN:2+942+R42+1+1+1::S1+42+1:20240229:010203+1:999:1+6:10:16+280:10020030:Alice:S:0:0'";
    let encryption = b"HNVSK:998:3+PIN:2+998+1+1::S1+1:20240229:010203+2:2:13:@8@\0\0\0\0\0\0\0\0:5:1+280:10020030:Alice:V:0:0+0'";
    for (wire, number) in [(signature.as_slice(), 2), (encryption.as_slice(), 998)] {
        let envelope = read(wire).expect("two-step header");
        match &envelope {
            Envelope::SignatureHeader(header) => {
                assert_eq!(header.profile.version, 2);
                assert_eq!(header.function, "942");
            }
            Envelope::EncryptionHeader(header) => {
                assert_eq!(header.profile.version, 2);
                assert_eq!(header.function, "998");
            }
            _ => panic!("expected a security header"),
        }
        let mut output = Vec::new();
        envelope
            .write_to(number, &mut MessageWriter::new(&mut output))
            .expect("write header");
        assert_eq!(output, wire);
    }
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
        assert!(read(signature.replace(from, to).as_bytes()).is_err());
    }
    let mut body = read(signature.as_bytes()).expect("two-step header");
    let Envelope::SignatureHeader(header) = &mut body else {
        panic!("expected signature header")
    };
    header.function = "999".into();
    let mut out = b"prefix".to_vec();
    assert!(body.write_to(2, &mut MessageWriter::new(&mut out)).is_err());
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
            read(header.as_bytes()).expect("header without a parameter value");
            let malformed = header.replace(algorithm, &format!("{algorithm}:@1@x"));
            assert!(read(malformed.as_bytes()).is_err());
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
        b"HNVSD:998:1+@1@x'",
        b"HNVSD:999:1+x'",
        b"HNVSD:999:1+@0@'",
        b"HNVSD:999:1+@1@x:extra'",
        b"HNVSD:999:1+@1@x+extra'",
    ] {
        assert!(read(bytes).is_err());
    }
    for (prefix, size) in [("HNSHA:7:2+R++", 100), ("HNSHA:7:2+R+@513@", 513)] {
        assert!(read(format!("{prefix}{}'", "x".repeat(size)).as_bytes()).is_err());
    }
}

/// Rejects container lengths which would exceed the lexer limit, without
/// modifying an existing message.
#[test]
fn rejects_oversized_container_on_write() {
    let envelope = Envelope::Data(Secret::new(vec![0; MAX_BINARY_LENGTH + 1]));
    let mut output = b"prefix'".to_vec();
    assert!(
        envelope
            .write_to(999, &mut MessageWriter::new(&mut output))
            .is_err()
    );
    assert_eq!(output, b"prefix'");
}

/// Confirms writer rollback after a partially emitted trailer and ensures
/// neither payload debug rendering nor validation errors display credentials.
#[test]
fn rejects_invalid_mutations_without_disclosing_credentials() {
    let mut envelope = read(b"HNSHA:7:2+R++private-pin:private-tan'").expect("decode credentials");
    let Envelope::SignatureTrailer {
        authentication: Authentication::PinTan(ref mut signature),
        ..
    } = envelope
    else {
        panic!("expected PIN/TAN")
    };
    assert!(!format!("{signature:?}").contains("private"));
    signature.tan = Some(Secret::new("bad\nprivate-tan".into()));
    assert!(!format!("{envelope:?}").contains("private"));
    let mut output = b"prefix'".to_vec();
    let err = envelope
        .write_to(7, &mut MessageWriter::new(&mut output))
        .expect_err("invalid TAN");
    assert!(!format!("{err:?}").contains("private"));
    assert_eq!(output, b"prefix'");
}
