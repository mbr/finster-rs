//! Wire fixtures for the single-payment tables of the FinTS 3.0 GV volume.

use finster::{
    parse_message,
    segments::{DecodeError, hk::Hkccs1},
};

/// Decodes a syntactically complete order fixture with binary framing intact.
fn decode(wire: &[u8]) -> Result<Hkccs1, DecodeError> {
    parse_message(wire).expect("wire grammar")[0].decode_as()
}

/// Checks binary transparency and the descriptor bound in Latin-1 bytes.
#[test]
fn order_fields() {
    let prefix = b"HKCCS:3:1+::001::280:12345678+";
    let suffix = b"+@5@A+'\xff@'";
    let mut order = decode(&[prefix.as_slice(), b"urn?:iso", suffix].concat()).expect("order");
    order.0.descriptor = "\u{e4}".repeat(256);
    assert_eq!(
        order.encode(3, None).expect("256-byte descriptor"),
        [prefix.as_slice(), &[0xe4; 256], suffix].concat()
    );
    order.0.descriptor.push('x');
    assert!(order.encode(3, None).is_err());
    order.0.descriptor.pop();
    order.0.document.clear();
    assert!(order.encode(3, None).is_err());
}

/// Requires a nonempty binary document even for printable contents.
#[test]
fn rejects_unframed_or_empty_document() {
    for document in ["text", "@0@"] {
        let wire = format!("HKCCS:3:1+I:B+desc+{document}'");
        assert!(matches!(
            decode(wire.as_bytes()),
            Err(DecodeError::Payload(_))
        ));
    }
}

/// International identifiers do not make a partial domestic identifier valid.
#[test]
fn rejects_subaccount_without_domestic_account() {
    assert!(matches!(
        decode(b"HKCCS:3:1+I:B::sub+desc+@1@x'"),
        Err(DecodeError::Payload(_))
    ));
}

/// Forbids a reference on an order header in either direction.
#[test]
fn order_header_forbids_reference() {
    let order = decode(b"HKCCS:3:1+I:B+desc+@1@x'").expect("unreferenced order");
    assert!(order.encode(3, Some(2)).is_err());
    assert!(decode(b"HKCCS:3:1:2+I:B+desc+@1@x'").is_err());
}
