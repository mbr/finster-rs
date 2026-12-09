//! Independent `HIPINS:1` fixtures, including PIN/TAN B.8.1's worked example.

use finster::{
    parse_message, security::pins::Hipins1, segments::SegmentPayload, wire::writer::MessageWriter,
};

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
    {
        let mut writer = MessageWriter::new(&mut out);
        let mut segment = writer
            .segment_with_reference(Hipins1::TYPE, 4, Hipins1::VERSION, 5)
            .expect("valid header");
        info.write(&mut segment).expect("valid rules");
    }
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
        "HIXYZS:1:1:2+1+0+0+5'",
        "HIPINS:1:1+1+0+0+5'",
    ] {
        let parsed = parse_message(input.as_bytes()).expect("valid wire framing");
        assert!(parsed[0].decode_as::<Hipins1>().is_err());
    }
}
