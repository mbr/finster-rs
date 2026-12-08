//! Fixture checks for versioned transaction layouts.

use finster::{
    business::{
        Error,
        transactions::{ChangedOrder, OrderReceipt, Transactions},
    },
    wire::ParsedSegment,
};

/// Parses one syntactically valid segment while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    finster::parse_message(wire)
        .expect("valid wire")
        .pop()
        .expect("segment")
}

/// Encodes a transaction and checks its exact representation.
fn encoded(body: &Transactions, reference: Option<u16>) -> Vec<u8> {
    let mut output = Vec::new();
    body.encode(3, reference)
        .expect("valid body")
        .write(&mut output);
    output
}

/// All order receipt versions have exactly one optional `an ..99` scalar.
#[test]
fn receipt_fixtures() {
    for (code, version) in [
        ("HIPPE", 1),
        ("HICSE", 1),
        ("HICVE", 1),
        ("HIDSE", 1),
        ("HIDSE", 2),
        ("HIDSC", 1),
        ("HIBSE", 1),
        ("HIBSE", 2),
        ("HIDDE", 1),
        ("HICME", 1),
        ("HIDME", 1),
        ("HIDME", 2),
        ("HIDMC", 1),
        ("HIBME", 1),
        ("HIBME", 2),
    ] {
        let prefix = format!("{code}:3:{version}:1");
        let wire = [prefix.as_bytes(), b"+fr\xfc??h'".as_slice()].concat();
        let receipt = Transactions::decode(&segment(&wire)).expect("receipt");
        assert_eq!(encoded(&receipt, Some(1)), wire);
        assert!(Transactions::decode(&segment(format!("{prefix}+id+old'").as_bytes())).is_err());
        let no_id =
            Transactions::decode(&segment(format!("{prefix}+'").as_bytes())).expect("omitted ID");
        assert_eq!(encoded(&no_id, Some(1)), format!("{prefix}'").as_bytes());
    }
    let expected = Transactions::Hidse2(OrderReceipt {
        order_id: Some("fr\u{fc}?h".into()),
    });
    assert_eq!(
        Transactions::decode(&segment(b"HIDSE:3:2:1+fr\xfc??h'")).expect("receipt"),
        expected
    );
}

/// Changing an order requires the current ID even if the previous ID is known.
#[test]
fn changed_order_fixtures() {
    for code in [
        "HICSA", "HICDN", "HICDU", "HIDSA", "HIBSA", "HIDDN", "HIDDU",
    ] {
        let wire = format!("{code}:3:1:2+new?+id+old?:id'");
        let result = Transactions::decode(&segment(wire.as_bytes())).expect("changed order");
        assert_eq!(encoded(&result, Some(2)), wire.as_bytes());
        assert!(Transactions::decode(&segment(format!("{code}:3:1:2++old'").as_bytes())).is_err());
    }
    assert_eq!(
        Transactions::decode(&segment(b"HIDDN:3:1:2+new?+id+old?:id'")).expect("changed order"),
        Transactions::Hiddn1(ChangedOrder {
            order_id: "new+id".into(),
            previous_order_id: Some("old:id".into())
        })
    );
}

/// Dated and undated account inquiries have distinct pagination positions.
#[test]
fn account_inquiry_fixtures() {
    for (code, version) in [
        ("HKKIF", 3),
        ("HKKIF", 4),
        ("HKKIF", 5),
        ("HKKIF", 6),
        ("HKKIF", 7),
        ("HKKAN", 7),
    ] {
        let wire = format!("{code}:3:{version}+::000123::280:11111111+J++resume?+1'");
        let body = Transactions::decode(&segment(wire.as_bytes())).expect("undated inquiry");
        assert_eq!(encoded(&body, None), wire.as_bytes());
    }
    for (code, version) in [("HKKAZ", 7), ("HKUTA", 1), ("HKUTA", 2)] {
        let wire = format!("{code}:3:{version}+DE001234:TESTDEFF+N++20240229+9999+resume?+1'");
        let body = Transactions::decode(&segment(wire.as_bytes())).expect("dated inquiry");
        assert_eq!(encoded(&body, None), wire.as_bytes());
        let inquiry = match body {
            Transactions::Hkkaz7(i) | Transactions::Hkuta1(i) | Transactions::Hkuta2(i) => i,
            _ => panic!("expected a dated inquiry"),
        };
        assert_eq!(inquiry.end.expect("end date").to_string(), "2024-02-29");
        assert!(inquiry.start.is_none());
        assert_eq!(inquiry.inquiry.max_entries, Some(9999));
        assert_eq!(inquiry.inquiry.continuation.as_deref(), Some("resume+1"));
        assert!(!inquiry.inquiry.all_accounts);
    }
}

/// The all-accounts flag does not make the account optional.
#[test]
fn rejects_malformed_inquiries() {
    for wire in [
        b"HKKIF:3:7++J'".as_slice(),
        b"HKKIF:3:7+DE001234:TESTDEFF+Y'",
        b"HKKIF:3:7+DE001234:TESTDEFF+J+01'",
        b"HKKAZ:3:7+DE001234:TESTDEFF+J+20230229'",
        b"HKKAZ:3:7+DE001234:TESTDEFF+J++++@1@A'",
    ] {
        assert!(matches!(
            Transactions::decode(&segment(wire)),
            Err(Error::Invalid(_))
        ));
    }
}

/// Known bodies reject bad framing and widths; other versions do not dispatch.
#[test]
fn rejects_noncanonical_or_unmodeled_fields() {
    for wire in [
        b"HICSA:3:1:2+@2@id'".as_slice(),
        b"HICSA:3:1:2+new:a'",
        b"HICSA:3:1:2+new+old+'",
        b"HICSE:3:1:2+\x00'",
        b"HICSE:3:1+id'",
        b"HKKIF:3:7:2+DE001234:TESTDEFF+J'",
    ] {
        assert!(matches!(
            Transactions::decode(&segment(wire)),
            Err(Error::Invalid(_))
        ));
    }
    assert!(matches!(
        Transactions::decode(&segment(b"HICSA:3:9+@2@id'")),
        Err(Error::Unsupported)
    ));
    for id in ["x".repeat(100), "\u{20ac}".into(), String::new()] {
        assert!(
            Transactions::Hicse1(OrderReceipt { order_id: Some(id) })
                .encode(3, Some(2))
                .is_err()
        );
    }
    let body = Transactions::Hicse1(OrderReceipt {
        order_id: Some("x".repeat(99)),
    });
    assert!(body.encode(999, Some(999)).is_ok());
    assert!(body.encode(3, None).is_err());
    assert!(body.encode(0, Some(2)).is_err());
    let inquiry =
        Transactions::decode(&segment(b"HKKIF:3:7+DE001234:TESTDEFF+J'")).expect("inquiry");
    assert!(inquiry.encode(3, Some(2)).is_err());
    assert!(body.encode(1, Some(1000)).is_err());
}
