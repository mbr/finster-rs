//! Checks canonical push registration segments and field validation.

#[path = "extensions/fixture.rs"]
mod fixture;

use finster::{
    extensions::push::{
        Hiprb1, Hiprbs1, Hiprls1, Hipua1, Hipuas1, Hipur1, Hipurs1, Hkprb1, Hkprl1, Hkpua1, Hkpur1,
        Product,
    },
    segments::SegmentPayload,
    serde::{de::from_body, ser::to_body},
    wire::writer::MessageWriter,
};
use fixture::parsed;

/// Decodes possibly unshortened groups and checks the exact canonical segment.
fn fixture<T: SegmentPayload>(reference: bool, input: &[u8], canonical: &[u8]) -> T {
    let header = format!("{}:4:{}", T::TYPE, T::VERSION);
    let wire = [
        header.as_bytes(),
        if reference { b":2" } else { b"" },
        input,
        b"'",
    ]
    .concat();
    let payload = parsed(&wire).decode_as::<T>().expect("valid push segment");
    let expected = [
        header.as_bytes(),
        if reference { b":2" } else { b"" },
        canonical,
        b"'",
    ]
    .concat();
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes)
        .write_payload(4, reference.then_some(2), &payload)
        .expect("valid push payload");
    assert_eq!(bytes, expected);
    payload
}

/// Exercises all registration, listing, removal and parameter schemas.
#[test]
fn exact_push_bodies() {
    let fields = b"+Ledger?+Desk+2.3+M\xfcller+Office";
    let product = Product {
        name: "Ledger+Desk".into(),
        version: "2.3".into(),
        manufacturer: "M\u{fc}ller".into(),
        system_name: "Office".into(),
    };
    assert_eq!(fixture::<Hiprb1>(true, fields, fields).product, product);
    assert_eq!(to_body(&product).expect("product encode"), fields);
    assert_eq!(
        from_body::<Product>(&parsed(&[b"HIPRB:4:1".as_slice(), fields, b"'"].concat()))
            .expect("product decode"),
        product
    );
    let reg = [fields.as_slice(), b"+INFO+HKISS"].concat();
    assert_eq!(
        fixture::<Hkpur1>(false, &[reg.as_slice(), b"++"].concat(), &reg).product,
        product
    );
    for body in [
        b"+tok??en+20280229:135708+INFO+HKISS".as_slice(),
        b"+tok??en++INFO",
        b"+tok??en+20280229+HKISS",
    ] {
        let reply = fixture::<Hipur1>(true, body, body);
        assert_eq!(reply.token.reveal(), "tok?en");
        assert!(matches!(
            fixture::<Hipua1>(false, body, body),
            Hipua1::Registered(_)
        ));
    }
    assert!(matches!(
        fixture::<Hipua1>(true, b"+++", b""),
        Hipua1::Deregistered
    ));
    for body in [
        b"+t++2.4++Office+INFO".as_slice(),
        b"+t++++Office",
        b"+t+Desk+2+Vendor+Office",
    ] {
        fixture::<Hkpua1>(false, body, body);
    }
    for body in [b"".as_slice(), b"++cont?'4", b"+9999", b"+1+resume"] {
        fixture::<Hkprb1>(false, body, body);
    }
    fixture::<Hkprl1>(true, b"+Office", b"+Office");
    fixture::<Hipuas1>(false, b"+999+3+4", b"+999+3+4");
    fixture::<Hiprls1>(true, b"+0+0+0", b"+0+0+0");
    fixture::<Hiprbs1>(true, b"+1+2+3+N", b"+1+2+3+N");
    let body = b"+999+3+4+wss?://endpoint/push:99:J:INFO:HKISS";
    fixture::<Hipurs1>(true, &[body.as_slice(), b"::"].concat(), body);
    fixture::<Hipurs1>(
        false,
        b"+0+0+0+https?://endpoint:1:N",
        b"+0+0+0+https?://endpoint:1:N",
    );
}

/// Checks rejection without logging the rejected field values.
fn invalid<T: SegmentPayload>(wire: &[u8]) {
    assert!(
        parsed(wire).decode_as::<T>().is_err(),
        "accepted invalid fixture"
    );
}

/// Rejects invalid framing, cardinality, conditional fields, and semantic limits.
#[test]
fn malformed_push_bodies() {
    for wire in [
        b"HKPUR:4:1+A+B+C+D+INFO++INFO'".as_slice(),
        b"HKPUR:4:1+A+B+C+D+HKTAN'",
        b"HKPUR:4:1+A+B+C+D'",
        b"HKPUR:4:1+A+B+C+D+@4@INFO'",
        b"HKPUR:4:1+ A+B+C+D+INFO'",
    ] {
        invalid::<Hkpur1>(wire);
    }
    for wire in [
        b"HIPUR:4:1+t+20290229+INFO'".as_slice(),
        b"HIPUR:4:1+t+20280229:235960+INFO'",
        b"HIPUR:4:1+t+@0@+INFO'",
        b"HIPUR:4:1+t++INFO:HKISS'",
        b"HIPUR:4:1+@1@t++INFO'",
    ] {
        invalid::<Hipur1>(wire);
    }
    for wire in [
        b"HIPUA:4:1+t'".as_slice(),
        b"HIPUA:4:1++20280101'",
        b"HIPUA:4:1+++INFO'",
    ] {
        invalid::<Hipua1>(wire);
    }
    invalid::<Hkpua1>(b"HKPUA:4:1+t+A+B+C++INFO'");
    for wire in [
        b"HKPRB:4:1+0'".as_slice(),
        b"HKPRB:4:1+01'",
        b"HKPRB:4:1+10000'",
        b"HKPRB:4:1+1++'",
    ] {
        invalid::<Hkprb1>(wire);
    }
    invalid::<Hiprb1>(b"HIPRB:4:1+A+1+B+C+D'");
    invalid::<Hkprl1>(b"HKPRL:4:2+Office'");
    invalid::<Hkprl1>(b"HKPRB:4:1+Office'");
    for wire in [
        b"HIPURS:4:1+1+1+1+wss?://e:00:J'".as_slice(),
        b"HIPURS:4:1+1+1+1+wss?://e:1:1'",
        b"HIPURS:4:1+1+1+1+wss?://e:1:J::INFO'",
        b"HIPURS:4:1+1+1+1+wss?://e:1:J:@0@'",
        b"HIPURS:4:1+1+1+1+ws?://e:1:J'",
    ] {
        invalid::<Hipurs1>(wire);
    }
    invalid::<Hiprbs1>(b"HIPRBS:4:1+1+1+1+J:N'");
    invalid::<Hipuas1>(b"HIPUAS:4:1+1+4+1'");
    invalid::<Hiprls1>(b"HIPRLS:4:1+1+0+5'");
}

/// Checks in-memory validation, the repetition ceiling, and outbound trimming.
#[test]
fn outbound_push_constraints() {
    let mut wire = b"+A+1+C+D".to_vec();
    for _ in 0..99 {
        wire.extend_from_slice(b"+INFO");
    }
    let mut request = fixture::<Hkpur1>(false, &wire, &wire);
    request.product.name = " A ".into();
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    writer
        .write_payload(4, None, &request)
        .expect("trim padded name");
    request.services.push("INFO".into());
    assert!(writer.write_payload(4, None, &request).is_err());
    invalid::<Hkpur1>(&[b"HKPUR:4:1".as_slice(), &wire, b"+'"].concat());
    for bad in [" ".into(), "x".repeat(33), "\u{100}".into()] {
        let value = Hkprl1 { system_name: bad };
        assert!(writer.write_payload(4, None, &value).is_err());
    }
    assert_eq!(bytes, [b"HKPUR:4:1".as_slice(), &wire, b"'"].concat());
}
