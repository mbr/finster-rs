//! Independent wire vectors for HBCI B.5, PIN/TAN B.9 and Secoder C.2.8.

use finster::{
    field::security::envelope::Authentication,
    parse_message,
    segments::{
        DecodeError, Segment, SegmentPayload,
        hn::{Hnsha2, Hnshk4, Hnvsd1, Hnvsk3},
    },
    serde::ser::to_body,
    wire::{MAX_BINARY_LENGTH, writer::MessageWriter},
};
use sec::Secret;

/// Parses exactly one wire segment and performs envelope schema validation.
fn read<T: SegmentPayload>(bytes: &[u8]) -> Result<T, DecodeError> {
    let segments = parse_message(bytes).expect("lexically valid fixture");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment")
    };
    segment.decode_as()
}

/// Checks the complete outgoing segment against an independent wire fixture.
fn check_write<T: SegmentPayload>(payload: T, number: u16, expected: &[u8]) {
    let mut output = Vec::new();
    Segment::new(number, payload)
        .write_to(&mut MessageWriter::new(&mut output))
        .expect("write supported segment");
    assert_eq!(output, expected);
}

/// Distinguishes the two non-PIN/TAN trailer layouts.
#[test]
fn decodes_and_writes_non_pin_tan_trailers() {
    check_write(
        Hnsha2 {
            control_reference: "R".into(),
            authentication: Authentication::NoInlineAuthentication,
        },
        7,
        b"HNSHA:7:2+R'",
    );

    let signed = b"HNSHA:7:2+R+@6@\0\xff:'?+'";
    let trailer = read::<Hnsha2>(signed).expect("inline signature");
    assert!(
        matches!(&trailer.authentication, Authentication::Signature(s) if s.reveal() == b"\0\xff:'?+")
    );
}

/// The signature schema accepts empty optional slots but emits the short form.
#[test]
fn canonicalizes_absent_signature_fields() {
    let canonical = b"HNSHK:2:4+RAH:7+1+A+1+3+2+0+1+1:6:1+6:10:19+040::Alice:D:0:1'";
    let explicit = b"HNSHK:2:4+RAH:7+1+A+1+3+2::+0+1::+1:6:1:+6:10:19+040::Alice:D:0:1+'";
    let header = read::<Hnshk4>(explicit).expect("optional fields explicitly omitted");
    check_write(header, 2, canonical);
}

/// DKB omits the receiver's system ID on inbound PIN `HNVSK` headers only.
#[test]
fn pin_receiver_without_system_id_is_read_only() {
    let wire = "HNVSK:998:3+PIN:1+998+1+2+1+2:2:13:@8@        :5:1+280:10020030:A:V:0:0+0'";
    let header = read::<Hnvsk3>(wire.as_bytes()).expect("receiver without a system ID");
    assert_eq!(header.identification.party, 2);
    assert!(header.identification.system_id.is_none());
    assert!(header.identification.cid.is_none());
    let mut out = Vec::new();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(998, None, &header)
            .is_err()
    );
    assert!(out.is_empty());
    for (from, to) in [
        ("+2+", "+1+"),
        ("+2+", "+2:@1@x+"),
        ("PIN:1", "PIN:3"),
        ("+998+", "+999+"),
    ] {
        assert!(read::<Hnvsk3>(wire.replace(from, to).as_bytes()).is_err());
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
        ("1::S1", "2"),
        (":S:0:0", ":V:0:0"),
        ("+1:2024", "+6:2024"),
        ("'", "+3:@1@x'"),
    ] {
        assert!(read::<Hnshk4>(signature.replace(from, to).as_bytes()).is_err());
    }
    let mut header = read::<Hnshk4>(signature.as_bytes()).expect("two-step header");
    header.function = "999".into();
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
    for function in ["2", "811"] {
        let header = format!(
            "HNSHK:2:4+RAH:9+{function}+REF+1+1+1:@3@CID:system+1+1:20240229:010203+1:6:1+6:10:19+280:10020030:Alice:S:0:0'"
        );
        read::<Hnshk4>(header.as_bytes()).expect("implicit hash parameter");
        assert!(read::<Hnshk4>(header.replace("1:6:1+", "1:6:1:@1@x+").as_bytes()).is_err());
    }
    for function in ["4", "811"] {
        let header = format!(
            "HNVSK:998:3+RAH:9+{function}+1+1:@3@CID:system+1:20240229:010203+2:18:14:@3@key:6:1+280:10020030:Alice:V:0:0+0'"
        );
        read::<Hnvsk3>(header.as_bytes()).expect("implicit IV");
        assert!(read::<Hnvsk3>(header.replace("key:6:1+", "key:6:1:@1@x+").as_bytes()).is_err());
    }
}

/// Distinguishes empty placeholder groups from zero-length binary fields.
#[test]
fn rejects_malformed_trailers_and_containers() {
    for bytes in [
        b"HNSHA:7:2:1+R++pin'".as_slice(),
        b"HNSHA:7:2'",
        b"HNSHA:7:2+0'",
        b"HNSHA:7:2+R+'",
        b"HNSHA:7:2+R+@0@'",
        b"HNSHA:7:2+R++'",
        b"HNSHA:7:2+R+@1@x+pin'",
        b"HNSHA:7:2+R+@0@+pin'",
        b"HNSHA:7:2+R+text'",
        b"HNSHA:7:2+R++:tan'",
        b"HNSHA:7:2+R++p:'",
        b"HNSHA:7:2+R++ p'",
        b"HNSHA:7:2+R++p:@1@t'",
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
    let envelope = Segment::new(999, payload);
    let mut output = b"prefix'".to_vec();
    assert!(
        envelope
            .write_to(&mut MessageWriter::new(&mut output))
            .is_err()
    );
    assert_eq!(output, b"prefix'");
}

/// Ensures neither payload debug rendering nor validation errors display credentials.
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
    let mut output = Vec::new();
    let err = Segment::new(7, envelope)
        .write_to(&mut MessageWriter::new(&mut output))
        .expect_err("invalid TAN");
    assert!(!format!("{err:?}").contains("private"));
}
