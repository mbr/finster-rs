//! Wire fixtures for the single-payment tables of the FinTS 3.0 GV volume.

use finster::{
    business::sal::{Account, International},
    catalog::sepa::{self, Order},
    field::{BankId, NationalAccount},
    parse_message,
    segments::{DecodeError, SegmentPayload},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};

/// Parses one fixture while retaining binary markers.
fn segment(wire: &[u8]) -> ParsedSegment {
    parse_message(wire)
        .expect("wire grammar")
        .pop()
        .expect("segment")
}

/// Frames a typed order using the Serde writer.
fn serde_wire<T: SegmentPayload + serde::Serialize>(
    order: &T,
    reference: Option<u16>,
) -> Result<Vec<u8>, WriteError> {
    let mut wire = Vec::new();
    MessageWriter::new(&mut wire).write_payload(3, reference, order)?;
    Ok(wire)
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
    let body =
        b"+DE89370400440532013000:COBADEFFXXX:0532013000::280:37040044+urn?:iso?:test+@5@A+'\xff@'";
    macro_rules! check {
        ($layout:ident, $header:literal) => {{
            let wire = [$header.as_bytes(), body].concat();
            let referenced = [$header.as_bytes(), b":2", body].concat();
            let referenced = segment(&referenced);
            assert!(referenced.decode_as::<sepa::$layout>().is_err());
            assert!(referenced.decode_serde_as::<sepa::$layout>().is_err());
            let parsed = segment(&wire);
            let value = parsed.decode_as::<sepa::$layout>().expect($header);
            let derived = parsed.decode_serde_as::<sepa::$layout>().expect($header);
            assert_eq!(value.0, order);
            assert_eq!(derived, value);
            assert!(value.encode(3, Some(2)).is_err());
            let legacy = value.encode(3, None).expect("encode");
            assert!(serde_wire(&derived, Some(2)).is_err());
            let framed = serde_wire(&derived, None).expect("Serde encode");
            assert_eq!(framed, legacy);
            assert_eq!(framed, wire);

            let malformed = segment(&[$header.as_bytes(), b"+I:B+desc+text'"].concat());
            assert!(malformed.decode_as::<sepa::$layout>().is_err());
            assert!(malformed.decode_serde_as::<sepa::$layout>().is_err());
            let mut invalid = value;
            invalid.0.document.clear();
            assert!(invalid.encode(3, None).is_err());
            assert!(serde_wire(&invalid, None).is_err());
        }};
    }
    check!(Hkccs1, "HKCCS:3:1");
    check!(Hkcse1, "HKCSE:3:1");
    check!(Hkipz1, "HKIPZ:3:1");
    check!(Hkdse1, "HKDSE:3:1");
    check!(Hkdse2, "HKDSE:3:2");
    check!(Hkdsc1, "HKDSC:3:1");
    check!(Hkbse1, "HKBSE:3:1");
    check!(Hkbse2, "HKBSE:3:2");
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
        let parsed = segment(wire.as_bytes());
        assert!(parsed.decode_as::<sepa::Hkccs1>().is_err(), "{body:?}");
        assert!(
            parsed.decode_serde_as::<sepa::Hkccs1>().is_err(),
            "{body:?}"
        );
    }
    assert!(matches!(
        segment(b"HKIPZ:1:2'").decode_as::<sepa::Hkipz1>(),
        Err(DecodeError::WrongLayout { .. })
    ));
}

/// Checks exchange of nationally identified accounts and enforces field bounds.
#[test]
fn optional_kti_slots_and_latin1_length() {
    let wire = b"HKCSE:3:1+::001::280:12345678+\xe4+@1@x'";
    let mut order = segment(wire)
        .decode_as::<sepa::Hkcse1>()
        .expect("scheduled order");
    assert!(matches!(order.0.account, Account::National(_)));
    assert_eq!(order.0.descriptor, "\u{e4}");
    assert_eq!(
        segment(wire).decode_serde_as::<sepa::Hkcse1>(),
        Ok(order.clone())
    );
    assert_eq!(order.encode(3, None).expect("encode"), wire);
    assert_eq!(serde_wire(&order, None).expect("Serde encode"), wire);
    order.0.descriptor = "\u{e4}".repeat(256);
    let bounded = order.encode(3, None).expect("256 Latin-1 bytes");
    assert_eq!(
        segment(&bounded).decode_serde_as::<sepa::Hkcse1>(),
        Ok(order.clone())
    );
    assert_eq!(serde_wire(&order, None).expect("Serde encode"), bounded);
    order.0.descriptor.push('x');
    assert!(order.encode(3, None).is_err());
    assert!(serde_wire(&order, None).is_err());
}
