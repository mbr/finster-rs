//! Independent `HIPINS:1` fixtures, including PIN/TAN B.8.1's worked example.

use finster::{parse_message, security::pins::Hipins1, wire::writer::MessageWriter};

#[test]
fn decodes_flattened_order_rules_and_restores_empty_positions() {
    let input = b"HIPINS:4:1:5+1+1+0+5:6:6:Kunden-Nr aus dem TAN-Brief::HKCCS:J:HKKAN:N:HKSAL:J:HKPAE:J:HKTLA:J:HKTLF:J'";
    let segments = parse_message(input).expect("wire fixture");
    let info = segments[0]
        .decode_as::<Hipins1>()
        .expect("PIN/TAN information");
    assert_eq!(info.max_pin, Some(6));
    assert_eq!(info.customer_label, None);
    assert_eq!(info.orders.len(), 6);
    assert_eq!(info.orders[1].segment, "HKKAN");
    assert!(!info.orders[1].tan_required);
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(4, Some(5), &info)
        .expect("valid rules");
    assert_eq!(out, input);
}

/// Retains the final DEG even if the bank advertises no limits or orders.
#[test]
fn sparse_parameter_groups_preserve_empty_positions() {
    for suffix in ["+", "+::7", "+:::Gr?+A", "+::::label"] {
        let prefix = "+1+0+0";
        let wire = format!("HIPINS:1:1:2{prefix}{suffix}'");
        let parsed = parse_message(wire.as_bytes()).expect("valid fixture");
        let value = parsed[0].decode_as::<Hipins1>().expect("PIN parameters");
        let mut out = Vec::new();
        MessageWriter::new(&mut out)
            .write_payload(1, Some(2), &value)
            .expect("valid parameters");
        assert_eq!(out, wire.as_bytes());
    }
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
        "HIPINS:1:1:2+1+0+5+5'",
        "HIPINS:1:2:2+1+0+0+5'",
        "HIXYZS:1:1:2+1+0+0+5'",
        "HIPINS:1:1+1+0+0+5'",
    ] {
        let parsed = parse_message(input.as_bytes()).expect("valid wire framing");
        assert!(parsed[0].decode_as::<Hipins1>().is_err());
    }
}
