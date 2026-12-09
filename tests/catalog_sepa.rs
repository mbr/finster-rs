//! Wire fixtures for the single-payment tables of the FinTS 3.0 GV volume.

use finster::{
    business::sal::{Account, International},
    catalog::sepa::{Order, Sepa},
    field::{BankId, NationalAccount},
    parse_message,
    wire::ParsedSegment,
};

/// Parses one fixture while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("wire grammar")
        .pop()
        .expect("segment")
}

/// Exercises each registered table against independently specified wire fields.
#[test]
fn single_order_tables() {
    let order = Order {
        account: Account::Both {
            international: International {
                iban: "DE89370400440532013000".parse().expect("IBAN"),
                bic: "COBADEFFXXX".parse().expect("BIC"),
            },
            national: NationalAccount {
                number: "0532013000".into(),
                subaccount: None,
                bank: BankId {
                    country: "280".parse().expect("country"),
                    code: Some("37040044".into()),
                },
            },
        },
        descriptor: "urn:iso:test".into(),
        document: b"A+'\xff@".to_vec(),
    };
    for (header, expected) in [
        ("HKCCS:3:1", Sepa::Hkccs1(order.clone())),
        ("HKCSE:3:1", Sepa::Hkcse1(order.clone())),
        ("HKIPZ:3:1", Sepa::Hkipz1(order.clone())),
        ("HKDSE:3:1", Sepa::Hkdse1(order.clone())),
        ("HKDSE:3:2", Sepa::Hkdse2(order.clone())),
        ("HKDSC:3:1", Sepa::Hkdsc1(order.clone())),
        ("HKBSE:3:1", Sepa::Hkbse1(order.clone())),
        ("HKBSE:3:2", Sepa::Hkbse2(order)),
    ] {
        let body = b"+DE89370400440532013000:COBADEFFXXX:0532013000::280:37040044+urn?:iso?:test+@5@A+'\xff@'";
        let wire = [header.as_bytes(), body].concat();
        let referenced = [header.as_bytes(), b":2", body].concat();
        assert!(Sepa::decode(&segment(&referenced)).is_err(), "{header}");
        assert!(expected.encode(3, Some(2)).is_err(), "{header}");
        assert_eq!(expected.encode(3, None).expect("encode"), wire);
        assert_eq!(
            Sepa::decode(&segment(&wire)).expect("decode"),
            Some(expected)
        );
    }
}

/// Rejects framing, cardinality, repertoire, and incomplete account groups.
#[test]
fn malformed_known_layouts() {
    for body in [
        "+I:B+desc+text'",
        "+I:B+desc+@0@'",
        "+I:B+@4@desc+@1@x'",
        "+I:B+desc:other+@1@x'",
        "+I:B+desc+@1@x:other'",
        "+I:B+desc+@1@x+'",
        "+I:B+\n+@1@x'",
        "+I+desc+@1@x'",
        "+@1@I:B+desc+@1@x'",
        "+::acct::280+desc+@1@x'",
        "+I:B::sub+desc+@1@x'",
    ] {
        let wire = format!("HKCCS:1:1{body}");
        assert!(Sepa::decode(&segment(wire.as_bytes())).is_err(), "{body:?}");
    }
    assert_eq!(
        Sepa::decode(&segment(b"HKIPZ:1:2'")).expect("not implemented"),
        None
    );
}

/// Checks exchange of nationally identified accounts and enforces field bounds.
#[test]
fn optional_kti_slots_and_latin1_length() {
    let wire = b"HKCSE:3:1+::001::280:12345678+\xe4+@1@x'";
    let Some(Sepa::Hkcse1(mut order)) = Sepa::decode(&segment(wire)).expect("decode") else {
        panic!("expected scheduled order");
    };
    assert!(matches!(order.account, Account::National(_)));
    assert_eq!(order.descriptor, "\u{e4}");
    assert_eq!(
        Sepa::Hkcse1(order.clone()).encode(3, None).expect("encode"),
        wire
    );
    order.descriptor = "\u{e4}".repeat(256);
    assert!(Sepa::Hkcse1(order.clone()).encode(3, None).is_ok());
    order.descriptor.push('x');
    assert!(Sepa::Hkcse1(order).encode(3, None).is_err());
}
