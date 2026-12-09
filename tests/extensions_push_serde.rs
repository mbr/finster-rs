//! Checks push registration Serde schemas against the original wire codec.

#[path = "extensions/fixture.rs"]
mod fixture;

use finster::{
    extensions::push::{
        Hiprb1, Hiprbs1, Hiprls1, Hipua1, Hipuas1, Hipur1, Hipurs1, Hkprb1, Hkprl1, Hkpua1, Hkpur1,
        Product,
    },
    segments::SegmentPayload,
    serde::{de::from_body, ser::to_body},
    wire::writer::{MessageWriter, WriteError},
};
use fixture::parsed;
use serde::{Serialize, de::DeserializeOwned};

/// Encodes either decoded value with the original codec under the test header.
fn legacy<T: SegmentPayload>(v: &T, reference: Option<u16>) -> Result<Vec<u8>, WriteError> {
    let mut bytes = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut bytes);
        let mut segment = match reference {
            None => writer.segment(T::TYPE, 4, T::VERSION),
            Some(r) => writer.segment_with_reference(T::TYPE, 4, T::VERSION, r),
        }?;
        v.write(&mut segment)?;
    }
    Ok(bytes)
}

/// Crosses both decoders with both encoders and compares exact canonical bytes.
fn parity<T: SegmentPayload<DecodeError = WriteError> + Serialize + DeserializeOwned>(
    reference: bool,
    input: &[u8],
    canonical: &[u8],
) -> T {
    let header = format!("{}:4:{}", T::TYPE, T::VERSION);
    let wire = [
        header.as_bytes(),
        if reference { b":2" } else { b"" },
        input,
        b"'",
    ]
    .concat();
    let segment = parsed(&wire);
    let old = segment.decode_as::<T>().expect("valid legacy payload");
    let new = segment
        .decode_serde_as::<T>()
        .expect("valid derived payload");
    let expected = [
        header.as_bytes(),
        if reference { b":2" } else { b"" },
        canonical,
        b"'",
    ]
    .concat();
    let reference = reference.then_some(2);
    for value in [&old, &new] {
        assert_eq!(to_body(value).expect("derived encode"), canonical);
        assert_eq!(legacy(value, reference).expect("legacy encode"), expected);
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .write_payload(4, reference, value)
            .expect("derived segment");
        assert_eq!(bytes, expected);
    }
    new
}

/// Exercises all registration, listing, removal and parameter schemas.
#[test]
fn exact_push_bodies() {
    let fields = b"+Ledger?+Desk+2.3+M\xfcller+Office";
    let product = parity::<Hiprb1>(true, fields, fields).product;
    assert_eq!(to_body(&product).expect("product encode"), fields);
    assert_eq!(
        from_body::<Product>(&parsed(&[b"HIPRB:4:1".as_slice(), fields, b"'"].concat()))
            .expect("product decode"),
        product
    );
    let reg = [fields.as_slice(), b"+INFO+HKISS"].concat();
    assert_eq!(
        parity::<Hkpur1>(false, &[reg.as_slice(), b"++"].concat(), &reg).product,
        product
    );
    for body in [
        b"+tok??en+20280229:135708+INFO+HKISS".as_slice(),
        b"+tok??en++INFO",
        b"+tok??en+20280229+HKISS",
    ] {
        let reply = parity::<Hipur1>(true, body, body);
        assert_eq!(reply.token.reveal(), "tok?en");
        assert!(matches!(
            parity::<Hipua1>(false, body, body),
            Hipua1::Registered(_)
        ));
    }
    assert!(matches!(
        parity::<Hipua1>(true, b"+++", b""),
        Hipua1::Deregistered
    ));
    for body in [
        b"+t++2.4++Office+INFO".as_slice(),
        b"+t++++Office",
        b"+t+Desk+2+Vendor+Office",
    ] {
        parity::<Hkpua1>(false, body, body);
    }
    for body in [b"".as_slice(), b"++cont?'4", b"+9999", b"+1+resume"] {
        parity::<Hkprb1>(false, body, body);
    }
    parity::<Hkprl1>(true, b"+Office", b"+Office");
    parity::<Hipuas1>(false, b"+999+3+4", b"+999+3+4");
    parity::<Hiprls1>(true, b"+0+0+0", b"+0+0+0");
    parity::<Hiprbs1>(true, b"+1+2+3+N", b"+1+2+3+N");
    let body = b"+999+3+4+wss?://endpoint/push:99:J:INFO:HKISS";
    parity::<Hipurs1>(true, &[body.as_slice(), b"::"].concat(), body);
    parity::<Hipurs1>(
        false,
        b"+0+0+0+https?://endpoint:1:N",
        b"+0+0+0+https?://endpoint:1:N",
    );
}

/// Requires matching rejection without comparing error text or exposing tokens.
fn invalid<T: SegmentPayload<DecodeError = WriteError> + DeserializeOwned>(wire: &[u8]) {
    let segment = parsed(wire);
    assert!(
        segment.decode_as::<T>().is_err(),
        "legacy accepted invalid fixture"
    );
    assert!(
        segment.decode_serde_as::<T>().is_err(),
        "serde accepted invalid fixture"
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
    let mut request = parity::<Hkpur1>(false, &wire, &wire);
    request.product.name = " A ".into();
    assert_eq!(to_body(&request).expect("trim padded name"), wire);
    request.services.push("INFO".into());
    assert!(to_body(&request).is_err() && legacy(&request, None).is_err());
    invalid::<Hkpur1>(&[b"HKPUR:4:1".as_slice(), &wire, b"+'"].concat());
    for bad in [" ".into(), "x".repeat(33), "\u{100}".into()] {
        let value = Hkprl1 { system_name: bad };
        assert!(to_body(&value).is_err() && legacy(&value, None).is_err());
    }
}
