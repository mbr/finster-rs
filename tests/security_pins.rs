//! Independent `HIPINS:1` fixtures, including PIN/TAN B.8.1's worked example.

use finster::{parse_message, security::pins::decode, wire::writer::MessageWriter};

#[test]
fn decodes_flattened_order_rules_and_restores_empty_positions() {
    let input = b"HIPINS:4:1:5+1+1+0+5:6:6:Kunden-Nr aus dem TAN-Brief::HKCCS:J:HKKAN:N:HKSAL:J:HKPAE:J:HKTLA:J:HKTLF:J'";
    let segments = parse_message(input).expect("wire fixture");
    let info = decode(&segments[0]).expect("PIN/TAN information");
    assert_eq!(info.max_pin, Some(6));
    assert_eq!(info.customer_label, None);
    assert_eq!(info.orders.len(), 6);
    assert_eq!(info.orders[1].segment, "HKKAN");
    assert!(!info.orders[1].tan_required);
    let mut out = Vec::new();
    info.write_to(&mut MessageWriter::new(&mut out), 4, 5)
        .expect("valid rules");
    assert_eq!(out, input);
}

#[test]
fn malformed_rules_are_not_interpreted_as_permissions() {
    for input in [
        "HIPINS:1:1:2+1+0+0+:::::HKCCS'",
        "HIPINS:1:1:2+1+0+0+:::::HKCCS:Y'",
        "HIPINS:1:1:2+1+0+0+@0@'",
        "HIPINS:1:1:2+1+0+5+5'",
        "HIPINS:1:2:2+1+0+0+5'",
    ] {
        let parsed = parse_message(input.as_bytes()).expect("valid wire framing");
        assert!(decode(&parsed[0]).is_err());
    }
}

#[test]
fn invalid_order_does_not_append_partial_segment() {
    let parsed = parse_message(b"HIPINS:1:1:2+1+0+0+:::::HKCCS:J'").expect("valid wire framing");
    let mut info = decode(&parsed[0]).expect("PIN/TAN information");
    info.orders[0].segment = "invalid".into();
    let mut out = b"prefix".to_vec();
    assert!(
        info.write_to(&mut MessageWriter::new(&mut out), 1, 2)
            .is_err()
    );
    assert_eq!(out, b"prefix");
}
