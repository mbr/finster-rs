//! Checks replacement PIN limits and failure handling.

use finster::{parse_message, security::pintan::Hkpae1, wire::writer::MessageWriter};
use sec::Secret;

/// The PIN limit counts Latin-1 characters, not the length of a Rust string.
#[test]
fn replacement_pin_length_limit() {
    for (length, valid) in [(99, true), (100, false)] {
        let mut wire = b"HKPAE:1:1+".to_vec();
        wire.resize(wire.len() + length, 0xe4);
        wire.push(b'\'');
        let parsed = parse_message(&wire).expect("valid framing");
        assert_eq!(parsed[0].decode_as::<Hkpae1>().is_ok(), valid);
    }
}

/// Invalid replacement PINs must neither leak into errors nor alter the message.
#[test]
fn failed_change_is_atomic() {
    let mut bytes = b"HKPSP:1:1'".to_vec();
    for pin in [
        String::new(),
        "secret".repeat(17),
        " secret".into(),
        "my\nsecret".into(),
    ] {
        let order = Hkpae1 {
            pin: Some(Secret::new(pin)),
        };
        let err = MessageWriter::new(&mut bytes)
            .write_payload(2, None, &order)
            .expect_err("invalid PIN");
        assert!(!format!("{err} {err:?}").contains("secret"));
        assert!(bytes == b"HKPSP:1:1'");
    }
}
