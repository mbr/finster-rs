//! Independent wire examples for the HBCI key-management and policy schemas.

use finster::{
    parse_message,
    security::{
        SecurityError,
        hbci::{self, Hbci, KeyManagement, KeyName, Operation},
    },
    wire::writer::MessageWriter,
};

/// Parses one framed wire segment before invoking the typed codec.
fn decoded(bytes: &[u8]) -> Result<Hbci, SecurityError> {
    let segments = parse_message(bytes).expect("lex fixture");
    assert_eq!(segments.len(), 1);
    hbci::decode(&segments[0])
}

/// Tests transmitted forms, including escaped Latin-1 text and opaque binary syntax.
#[test]
fn independent_segment_fixtures() {
    let wires: &[&[u8]] = &[
        b"HKISA:4:3+2+124+RAH:10+280:12345678:bank:V:999:999'",
        b"HKSAK:5:3+2+112+RAH:7+280:12345678:K\xfc?+?:nde:D:1:0+6:19:10:@4@+:'\xff:12:@4@\x00\x01\x00\x01:13+3:@4@c+?:'",
        b"HIISA:6:3:4+1+D?+1+12+224+280:12345678:bank:V:2:1+5:18:10:@2@\xfe\xff:12:@3@\x01\x00\x01:13'",
        b"HKSSP:5:3+2+130+RAH:9+280:12345678:customer:S:4:2+501'",
        b"HKSSP:5:3+2+130+RAH:7+280:12345678:customer:S:4:2+999++1:@1@x'",
        b"HISSP:6:3:5+1+dialog+9999+231+280:12345678:personal:S:4:2+1+6:20240229:235959'",
        b"HISSP:6:3:5+1+dialog+1+231+280:12345678:personal:S:4:2+999+6'",
        b"HICERS:6:1:4+999+3+4+1:J:J:N:J:RAH:7:RDH:6:7'",
        b"HICERS:6:1:4+1+0+0+0:N::::RAH:7'",
        b"HICERS:6:1:4+1+0+0+0:N'",
    ];
    for &wire in wires {
        let value = decoded(wire).expect("decode literal");
        let mut out = Vec::new();
        value
            .write_to(&mut MessageWriter::new(&mut out))
            .expect("write");
        assert_eq!(out, wire);
    }
    let Hbci::Key(change) = decoded(wires[1]).expect("change") else {
        panic!("wrong operation")
    };
    assert_eq!(change.name.owner.reveal(), "K\u{fc}+:nde");
    let Operation::Change { profile, key } = change.operation else {
        panic!("wrong function")
    };
    assert_eq!(profile, 7);
    assert_eq!(key.modulus.reveal(), b"+:'\xff");
    assert_eq!(
        change.certificate.expect("present").contents.reveal(),
        b"c+?:"
    );
}

/// Creates a new request without using the decoder to populate any fields.
#[test]
fn constructs_key_request() {
    let body = KeyManagement {
        number: 7,
        reference: None,
        name: KeyName {
            bank: "12345678".into(),
            owner: sec::Secret::new("b:ank".into()),
            kind: 'S',
            number: 999,
            version: 999,
        },
        operation: Operation::Request { profile: 9 },
        certificate: None,
    };
    let mut out = Vec::new();
    body.write_to(&mut MessageWriter::new(&mut out))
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
            assert_eq!(decoded(wire.as_bytes()).is_ok(), count == 9);
        }
    }
}

/// Rejects schema violations even when the generic lexer accepts the message.
#[test]
fn rejects_malformed_segments() {
    for wire in [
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
        "HKSAK:5:3+2+112+RAH:7+280:12345678:u:V:1:1+5:19:10:@1@x:12:@3@\x01\x00\x01:13'",
        "HKSAK:5:3+2+112+RAH:7+280:12345678:u:V:1:1+5:18:10:y:12:@3@\x01\x00\x01:13'",
        "HKSAK:5:3+2+112+RAH:7+280:12345678:u:V:1:1+5:18:10:@1@x:12:@1@z:13'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+502'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+6:20230229'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+6::130000'",
        "HKSSP:5:3+2+130+RAH:9+280:12345678:u:S:1:1+501+6:20240229:125960'",
        "HISSP:2:3:4+1+dialog+1+231+280:12345678:u:S:1:1+501'",
        "HISSP:2:3+1+dialog+1+231+280:12345678:u:S:1:1+501+6'",
        "HISSP:2:3:4+1+dialog+0+231+280:12345678:u:S:1:1+501+6'",
        "HICERS:6:1:4+1+4+0+0:N'",
        "HICERS:6:1:4+1+0+0+2:N'",
        "HICERS:6:1:4+1+0+0+0:N:J:N'",
        "HICERS:6:1:4+1+0+0+0:@1@J'",
        "HICERS:6:1:4+1+0+0+0:N::::RAH:9'",
        "HICERS:6:1:4+1+0+0+0:N::::RDH'",
    ] {
        assert!(decoded(wire.as_bytes()).is_err(), "accepted {wire}");
    }
}

/// Rejects overlength binary fields and keeps outgoing validation atomic.
#[test]
fn enforces_binary_limits_and_redacts_values() {
    for size in [4096, 4097] {
        let wire = format!(
            "HKISA:4:3+2+124+RAH:7+280:12345678:person:V:999:999+3:@{size}@{}'",
            "X".repeat(size)
        );
        assert_eq!(decoded(wire.as_bytes()).is_ok(), size == 4096);
    }
    for size in [512, 513] {
        let wire = format!(
            "HKSAK:5:3+2+112+RAH:9+280:12345678:u:V:1:1+5:2:10:@{size}@{}:12:@3@\x01\x00\x01:13'",
            "X".repeat(size)
        );
        assert_eq!(decoded(wire.as_bytes()).is_ok(), size == 512);
    }
    let Hbci::Key(mut value) =
        decoded(b"HKISA:4:3+2+124+RAH:7+280:12345678:privateOwner:V:999:999+3:@11@privateCert'")
            .expect("decode")
    else {
        panic!("not key")
    };
    let debug = format!("{value:?}");
    assert!(!debug.contains("private"));
    assert!(!debug.contains("112, 114, 105"));
    value.name.version = 1000;
    let mut out = b"prefix".to_vec();
    assert!(value.write_to(&mut MessageWriter::new(&mut out)).is_err());
    assert_eq!(out, b"prefix");
}
