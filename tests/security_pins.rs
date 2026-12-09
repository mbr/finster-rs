//! Independent `HIPINS:1` fixtures, including PIN/TAN B.8.1's worked example.

use finster::{parse_message, security::pins::Hipins1, wire::writer::MessageWriter};

/// Reads the alternating order identifiers and TAN flags after the label slots.
#[test]
fn reads_order_rules_from_the_worked_example() {
    let input = b"HIPINS:4:1:5+1+1+0+5:6:6:Kunden-Nr aus dem TAN-Brief::HKCCS:J:HKKAN:N:HKSAL:J:HKPAE:J:HKTLA:J:HKTLF:J'";
    let segments = parse_message(input).expect("wire fixture");
    let info = segments[0]
        .decode_as::<Hipins1>()
        .expect("PIN/TAN information");
    assert_eq!(info.orders.len(), 6);
    assert_eq!(info.orders[1].segment, "HKKAN");
    assert!(!info.orders[1].tan_required);
}

/// Retains the final DEG even if the bank advertises no limits or orders.
#[test]
fn empty_limits_still_require_a_parameter_group() {
    let segments = parse_message(b"HIPINS:1:1:2+1+0+0+::::'").expect("valid framing");
    let info = segments[0].decode_as::<Hipins1>().expect("omitted limits");
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(1, Some(2), &info)
        .expect("empty parameter group");
    assert_eq!(out, b"HIPINS:1:1:2+1+0+0+'");
}

/// Rejects invalid transaction identifiers without appending a partial response.
#[test]
fn invalid_order_does_not_append_partial_segment() {
    let parsed = parse_message(b"HIPINS:1:1:2+1+0+0+:::::HKCCS:J'").expect("valid framing");
    let mut info = parsed[0]
        .decode_as::<Hipins1>()
        .expect("PIN/TAN information");
    info.orders[0].segment = "invalid".into();
    let mut out = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut out)
            .write_payload(1, Some(2), &info)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}

#[test]
fn malformed_rules_are_not_interpreted_as_permissions() {
    for input in [
        "HIPINS:1:1:2+1+0+0+:::::HKCCS'",
        "HIPINS:1:1:2+1+0+0+:::::HKCCS:Y'",
        "HIPINS:1:1:2+1+0+0+@0@'",
        "HIPINS:1:1:2+1+0+0+05'",
        "HIPINS:1:1:2+1+0+0+9:8'",
        "HIPINS:1:1:2+1+0+0+::: padded'",
        "HIPINS:1:1:2+1+0+0+:::::hkABC:J'",
        "HIPINS:1:1:2+1+0+0'",
        "HIPINS:1:1+1+0+0+5'",
    ] {
        let parsed = parse_message(input.as_bytes()).expect("valid wire framing");
        assert!(parsed[0].decode_as::<Hipins1>().is_err());
    }
}
