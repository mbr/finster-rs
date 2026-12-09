//! Independent wire examples for the HBCI key-management and policy schemas.

use finster::{
    parse_message,
    security::{
        SecurityError,
        hbci::{Hicers1, Hiisa3, Hissp3, Hkisa3, Hksak3, Hkssp3, KeyName},
    },
    segments::{DecodeError, Segment, SegmentPayload},
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses a single fixture, preserving the transmitted header and framing.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [s] = parse_message(wire)
        .expect("lex fixture")
        .try_into()
        .expect("one segment");
    s
}

/// Writes the decoded payload under its transmitted number and reference.
fn roundtrip<T>(wire: &[u8]) -> T
where
    T: SegmentPayload<DecodeError = SecurityError> + serde::Serialize + serde::de::DeserializeOwned,
{
    let s = parsed(wire);
    let value = s.decode_as::<T>().expect("decode fixture");
    let start = wire.iter().position(|&b| b == b'+').expect("body");
    assert_eq!(
        to_body(&value).expect("Serde encode"),
        &wire[start..wire.len() - 1]
    );
    let independent: T = from_body(&s).expect("Serde decode");
    for payload in [&value, &independent] {
        let mut out = Vec::new();
        let mut writer = MessageWriter::new(&mut out);
        let mut seg = match s.reference() {
            Some(r) => writer.segment_with_reference(T::TYPE, s.seg_num(), T::VERSION, r),
            None => writer.segment(T::TYPE, s.seg_num(), T::VERSION),
        }
        .expect("write header");
        payload.write(&mut seg).expect("write body");
        drop(seg);
        assert_eq!(out, wire);
    }
    value
}

/// Tests transmitted forms, including escaped Latin-1 text and opaque binary syntax.
#[test]
fn independent_segment_fixtures() {
    roundtrip::<Hkisa3>(b"HKISA:4:3+2+124+RAH:10+280:12345678:bank:V:999:999'");
    let change_wire = b"HKSAK:5:3+2+112+RAH:7+280:12345678:K\xfc?+?:nde:D:1:0+6:19:10:@4@+:'\xff:12:@4@\x00\x01\x00\x01:13+3:@4@c+?:'";
    assert!(matches!(
        parsed(change_wire).decode_as::<Hkisa3>(),
        Err(DecodeError::WrongLayout { .. })
    ));
    let change = roundtrip::<Hksak3>(change_wire);
    assert_eq!(change.name.owner.reveal(), "K\u{fc}+:nde");
    assert_eq!(change.profile, 7);
    assert_eq!(change.key.modulus.reveal(), b"+:'\xff");
    assert_eq!(
        change.certificate.expect("present").contents.reveal(),
        b"c+?:"
    );
    roundtrip::<Hiisa3>(b"HIISA:6:3:4+1+D?+1+12+224+280:12345678:bank:V:2:1+5:18:10:@2@\xfe\xff:12:@3@\x01\x00\x01:13'");
    roundtrip::<Hkssp3>(b"HKSSP:5:3+2+130+RAH:9+280:12345678:customer:S:4:2+501'");
    roundtrip::<Hkssp3>(b"HKSSP:5:3+2+130+RAH:7+280:12345678:customer:S:4:2+999++1:@1@x'");
    let without_timestamp = parsed(b"HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+'");
    assert!(
        without_timestamp
            .decode_as::<Hkssp3>()
            .expect("legacy")
            .effective
            .is_none()
    );
    assert!(
        without_timestamp
            .decode_serde_as::<Hkssp3>()
            .expect("Serde")
            .effective
            .is_none()
    );
    roundtrip::<Hissp3>(
        b"HISSP:6:3:5+1+dialog+9999+231+280:12345678:personal:S:4:2+1+6:20240229:235959'",
    );
    roundtrip::<Hissp3>(b"HISSP:6:3:5+1+dialog+1+231+280:12345678:personal:S:4:2+999+6'");
    roundtrip::<Hicers1>(b"HICERS:6:1:4+999+3+4+1:J:J:N:J:RAH:7:RDH:6:7'");
    roundtrip::<Hicers1>(b"HICERS:6:1:4+1+0+0+0:N::::RAH:7'");
    roundtrip::<Hicers1>(b"HICERS:6:1:4+1+0+0+0:N'");
}

/// Creates a new request without using the decoder to populate any fields.
#[test]
fn constructs_key_request() {
    let body = Hkisa3 {
        name: KeyName {
            bank: "12345678".into(),
            owner: sec::Secret::new("b:ank".into()),
            kind: 'S',
            number: 999,
            version: 999,
        },
        profile: 9,
        certificate: None,
    };
    let mut padded = body.clone();
    padded.name.owner = sec::Secret::new(" b:ank ".into());
    assert_eq!(
        to_body(&padded).expect("encode padded owner"),
        b"+2+124+RAH:9+280:12345678:b?:ank:S:999:999"
    );
    let mut out = Vec::new();
    Segment::new(7, body)
        .write_to(&mut MessageWriter::new(&mut out))
        .expect("write request");
    assert_eq!(out, b"HKISA:7:3+2+124+RAH:9+280:12345678:b?:ank:S:999:999'");
}

/// Verifies the inclusive repetition limits of the certificate policy group.
#[test]
fn bounds_policy_repetitions() {
    for count in [9, 10] {
        for suffix in [
            ":RAH:7".repeat(count),
            format!(":RDH{}", ":6".repeat(count)),
        ] {
            let wire = format!("HICERS:6:1:4+1+0+0+0:N:J:J:J{suffix}'");
            assert_eq!(
                parsed(wire.as_bytes()).decode_serde_as::<Hicers1>().is_ok(),
                count == 9
            );
            assert_eq!(
                parsed(wire.as_bytes()).decode_as::<Hicers1>().is_ok(),
                count == 9
            );
        }
    }
}

/// Requires a concrete decoder to reject each malformed fixture.
fn reject<T: SegmentPayload + serde::de::DeserializeOwned>(fixtures: &[&str]) {
    for wire in fixtures {
        assert!(
            parsed(wire.as_bytes()).decode_serde_as::<T>().is_err(),
            "Serde accepted {wire}"
        );
        assert!(
            parsed(wire.as_bytes()).decode_as::<T>().is_err(),
            "accepted {wire}"
        );
    }
}

/// Rejects schema violations even when the generic lexer accepts the message.
#[test]
fn rejects_malformed_segments() {
    reject::<Hkisa3>(&[
        "HKISA:4:3+2+124+RAH:10+280:12345678:bank:V:999:99+'",
        "HKISA:4:2+2+124+RAH:9+280:12345678:u:V:1:1'",
        "HKISA:4:3:1+2+124+RAH:9+280:12345678:u:V:1:1'",
        "HKISA:4:3+1+124+RAH:9+280:12345678:u:V:1:1'",
        "HKISA:4:3+2:0+124+RAH:9+280:12345678:u:V:1:1'",
        "HKISA:4:3+2+112+RAH:9+280:12345678:u:V:1:1'",
        "HKISA:4:3+2+124+PIN:1+280:12345678:u:V:1:1'",
        "HKISA:4:3+2+124+RAH:9+280:12345678:u:D:1:1'",
        "HKISA:4:3+2+124+RAH:9+280:1234567x:u:V:1:1'",
        "HKISA:4:3+2+124+RAH:9+280:12345678:u:V:01:1'",
        "HKISA:4:3+2+124+RAH:9+280:12345678:u:@1@V:1:1'",
        "HKISA:4:3+2+124+RAH:7+280:12345678:u:V:1:1+3:abc'",
        "HKISA:4:3+2+124+RAH:7+280:12345678:u:V:1:1+3:@0@'",
    ]);
    reject::<Hksak3>(&[
        "HKSAK:5:3+2+112+RAH:7+280:12345678:u:V:1:1+5:19:10:@1@x:12:@3@\x01\x00\x01:13'",
        "HKSAK:5:3+2+112+RAH:7+280:12345678:u:V:1:1+5:18:10:y:12:@3@\x01\x00\x01:13'",
        "HKSAK:5:3+2+112+RAH:7+280:12345678:u:V:1:1+5:18:10:@1@x:12:@1@z:13'",
    ]);
    reject::<Hiisa3>(&[
        "HIISA:6:3:4+1+D+12+224+280:12345678:b:V:2:1+5:18:10:@1@x:12:@3@\x01\x00\x01:12'",
    ]);
    reject::<Hkssp3>(&[
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501++'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+502'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+6:20230229'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+6::130000'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+6:20240229:125960'",
    ]);
    reject::<Hissp3>(&[
        "HISSP:2:3:4+1+dialog+1+231+280:12345678:u:S:1:1+501'",
        "HISSP:2:3+1+dialog+1+231+280:12345678:u:S:1:1+501+6'",
        "HISSP:2:3:4+1+dialog+0+231+280:12345678:u:S:1:1+501+6'",
    ]);
    reject::<Hicers1>(&[
        "HICERS:6:1:4+1+4+0+0:N'",
        "HICERS:6:1:4+1+0+0+2:N'",
        "HICERS:6:1:4+1+0+0+0:N:J:N'",
        "HICERS:6:1:4+1+0+0+0:@1@J'",
        "HICERS:6:1:4+1+0+0+0:N::::RAH:9'",
        "HICERS:6:1:4+1+0+0+0:N::::RDH'",
    ]);
}

/// Rejects overlength binary fields and keeps outgoing validation atomic.
#[test]
fn enforces_binary_limits_and_redacts_values() {
    for size in [4096, 4097] {
        let wire = format!(
            "HKISA:4:3+2+124+RAH:7+280:12345678:person:V:999:999+3:@{size}@{}'",
            "X".repeat(size)
        );
        assert_eq!(
            parsed(wire.as_bytes()).decode_serde_as::<Hkisa3>().is_ok(),
            size == 4096
        );
        assert_eq!(
            parsed(wire.as_bytes()).decode_as::<Hkisa3>().is_ok(),
            size == 4096
        );
    }
    for size in [512, 513] {
        let wire = format!(
            "HKSAK:5:3+2+112+RAH:9+280:12345678:u:V:1:1+5:2:10:@{size}@{}:12:@3@\x01\x00\x01:13'",
            "X".repeat(size)
        );
        assert_eq!(
            parsed(wire.as_bytes()).decode_serde_as::<Hksak3>().is_ok(),
            size == 512
        );
        assert_eq!(
            parsed(wire.as_bytes()).decode_as::<Hksak3>().is_ok(),
            size == 512
        );
    }
    let mut value =
        parsed(b"HKISA:4:3+2+124+RAH:7+280:12345678:privateOwner:V:999:999+3:@11@privateCert'")
            .decode_as::<Hkisa3>()
            .expect("decode");
    let debug = format!("{value:?}");
    assert!(!debug.contains("private"));
    assert!(!debug.contains("112, 114, 105"));
    value.name.version = 1000;
    assert!(to_body(&value).is_err());
    let mut out = b"prefix".to_vec();
    assert!(
        Segment::new(4, value)
            .write_to(&mut MessageWriter::new(&mut out))
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
