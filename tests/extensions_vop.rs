//! Original wire fixtures for FinTS 3.0 VOP C.10.7.

#[path = "extensions/fixture.rs"]
mod fixture;
#[path = "extensions/parameters.rs"]
mod parameters;
#[path = "extensions/result.rs"]
mod result;
use finster::{
    extensions::vop::{
        Hivoo1, Hkvoo1, Hkvpa1, Hkvpp1,
        parameters::{Hivoos1, Hivpas1, Hivpps1},
        result::Hivpp1,
    },
    segments::{Segment, SegmentPayload},
    serde::ser::to_body,
    wire::writer::{MessageWriter, WriteError},
};
use fixture::parsed;
use serde::{Serialize, de::DeserializeOwned};

/// Encodes one typed segment with a stable fixture number.
fn encode<T: SegmentPayload>(body: T, reference: Option<u16>) -> Result<Vec<u8>, WriteError> {
    let mut bytes = vec![];
    let mut writer = MessageWriter::new(&mut bytes);
    match reference {
        None => Segment::new(4, body).write_to(&mut writer)?,
        Some(r) => body.write(&mut writer.segment_with_reference(T::TYPE, 4, T::VERSION, r)?)?,
    }
    Ok(bytes)
}

/// Verifies layout, encoding, and the typed interpretation independently.
#[test]
fn verification_and_opt_out_orders_match_original_wire() {
    let request = Hkvpp1 {
        report_descriptors: vec!["urn:example:a".into(), "urn:example:b".into()],
        polling_id: Some(vec![0xff, b'+', b'\'']),
        max_entries: None,
        continuation: Some("n+2".into()),
    };
    let wire = b"HKVPP:4:1+urn?:example?:a:urn?:example?:b+@3@\xff+'++n?+2'";
    assert_eq!(parsed(wire).decode_as::<Hkvpp1>().expect("poll"), request);
    assert_eq!(encode(request, None).expect("encode poll"), wire);

    let wire = b"HKVPP:4:1+urn?:example+++cursor'";
    let request = parsed(wire)
        .decode_as::<Hkvpp1>()
        .expect("continuation without polling ID");
    assert!(request.polling_id.is_none());
    assert_eq!(encode(request, None).expect("encode continuation"), wire);

    let wire = b"HKVPP:4:1+r++9999'";
    let page = parsed(wire)
        .decode_as::<Hkvpp1>()
        .expect("page size without continuation");
    assert_eq!(page.max_entries, Some(9999));
    assert_eq!(encode(page, None).expect("encode page size"), wire);

    let id = vec![0, b':', b'@'];
    let confirmation = Hkvpa1 { vop_id: id.clone() };
    let wire = b"HKVPA:4:1+@3@\0:@'";
    assert_eq!(
        parsed(wire).decode_as::<Hkvpa1>().expect("confirmation"),
        confirmation
    );
    assert_eq!(
        encode(confirmation, None).expect("encode confirmation"),
        wire
    );
    assert_eq!(
        parsed(b"HKVOO:4:1'")
            .decode_as::<Hkvoo1>()
            .expect("opt out"),
        Hkvoo1
    );
    assert_eq!(encode(Hkvoo1, None).expect("encode opt out"), b"HKVOO:4:1'");
    let response = Hivoo1 {
        vop_id: id,
        disclosure: Some("Pr\u{fc}fen: A+B".into()),
    };
    assert_eq!(
        parsed(b"HIVOO:4:1:3+@3@\0:@+Pr\xfcfen?: A?+B'")
            .decode_as::<Hivoo1>()
            .expect("response"),
        response
    );
    assert_eq!(
        encode(response, Some(3)).expect("encode response"),
        b"HIVOO:4:1:3+@3@\0:@+Pr\xfcfen?: A?+B'"
    );
}

/// Checks the independently framed legacy segment and both typed interpretations.
fn parity<T>(value: T, prefix: &[u8], body: &[u8], reference: Option<u16>)
where
    T: Clone + std::fmt::Debug + DeserializeOwned + Eq + SegmentPayload + Serialize,
    T::DecodeError: std::fmt::Debug,
{
    let literal = [prefix, body, b"'"].concat();
    assert_eq!(
        encode(value.clone(), reference).expect("legacy encode"),
        literal
    );
    assert_eq!(to_body(&value).expect("serde encode"), body);
    let mut wire = Vec::new();
    MessageWriter::new(&mut wire)
        .write_payload(4, reference, &value)
        .expect("serde segment");
    assert_eq!(wire, literal);
    let segment = parsed(&literal);
    assert_eq!(segment.decode_as::<T>().expect("legacy decode"), value);
    assert_eq!(segment.decode_serde_as::<T>().expect("serde decode"), value);
}

/// Exercises variable report width, interior omissions, binary framing and Latin-1.
#[test]
fn order_serde_bodies_match_legacy_and_literal() {
    let mut request = Hkvpp1 {
        report_descriptors: vec!["r:a".into(), "r+b".into()],
        polling_id: None,
        max_entries: None,
        continuation: None,
    };
    parity(request.clone(), b"HKVPP:4:1", b"+r?:a:r?+b", None);
    request.max_entries = Some(9999);
    parity(request.clone(), b"HKVPP:4:1", b"+r?:a:r?+b++9999", None);
    request.max_entries = None;
    request.polling_id = Some(vec![0xff, b'+', b'\'']);
    request.continuation = Some("c?2".into());
    parity(request, b"HKVPP:4:1", b"+r?:a:r?+b+@3@\xff+'++c??2", None);
    parity(
        Hkvpa1 {
            vop_id: vec![0, b':', b'@'],
        },
        b"HKVPA:4:1",
        b"+@3@\0:@",
        None,
    );
    parity(Hkvoo1, b"HKVOO:4:1", b"", None);
    parity(Hkvoo1, b"HKVOO:4:1:3", b"", Some(3));
    parity(
        Hivoo1 {
            vop_id: vec![0],
            disclosure: None,
        },
        b"HIVOO:4:1",
        b"+@1@\0",
        None,
    );
    parity(
        Hivoo1 {
            vop_id: vec![0],
            disclosure: Some("Pr\u{fc}fen:A+B".into()),
        },
        b"HIVOO:4:1:3",
        b"+@1@\0+Pr\xfcfen?:A?+B",
        Some(3),
    );
}

/// Exercises public decoding and encoding of bank result and parameter groups.
#[test]
fn bank_payloads_preserve_parameter_lists_and_polling_positions() {
    let poll = b"HIVPP:4:1:3+++@2@id+++++3'";
    assert_eq!(
        encode(
            parsed(poll).decode_as::<Hivpp1>().expect("polling result"),
            Some(3)
        )
        .expect("encode result"),
        poll
    );
    let check = b"HIVPPS:4:1:3+5+1+3+250:J:S:N:J:urn?:a;urn?:b:HKCCS:HKCCM'";
    assert_eq!(
        encode(
            parsed(check)
                .decode_as::<Hivpps1>()
                .expect("check parameters"),
            Some(3)
        )
        .expect("encode parameters"),
        check
    );
    let execute = b"HIVPAS:4:1:3+9+2+4'";
    assert_eq!(
        encode(
            parsed(execute)
                .decode_as::<Hivpas1>()
                .expect("execution parameters"),
            Some(3)
        )
        .expect("encode parameters"),
        execute
    );
    let opt_out = b"HIVOOS:4:1:3+1+0+0+N:HKCCM'";
    assert_eq!(
        encode(
            parsed(opt_out)
                .decode_as::<Hivoos1>()
                .expect("opt-out parameters"),
            Some(3)
        )
        .expect("encode parameters"),
        opt_out
    );
}

/// Rejects malformed local dependencies, framing, counts, and field widths.
#[test]
fn rejects_invalid_orders_in_both_codecs() {
    for wire in [
        b"HKVPP:4:1'".as_slice(),
        b"HKVPP:4:1+r::s'",
        b"HKVPP:4:1+ padded'",
        b"HKVPP:4:1+@1@r'",
        b"HKVPP:4:1+r+@2@id'",
        b"HKVPP:4:1+r+text++point'",
        b"HKVPP:4:1+r++01'",
        b"HKVPP:4:1+r++0'",
        b"HKVPP:4:1+r++10000'",
        b"HKVPP:4:1+r++7+point+extra'",
        b"HKVPP:4:2+r'",
    ] {
        assert!(parsed(wire).decode_as::<Hkvpp1>().is_err(), "{wire:?}");
        assert!(
            parsed(wire).decode_serde_as::<Hkvpp1>().is_err(),
            "{wire:?}"
        );
    }
    let mut request = Hkvpp1 {
        report_descriptors: vec!["R".into(); 100],
        polling_id: None,
        max_entries: None,
        continuation: None,
    };
    assert!(to_body(&request).is_err());
    assert!(encode(request.clone(), None).is_err());
    request.report_descriptors = vec!["a".repeat(257)];
    assert!(to_body(&request).is_err());
    assert!(encode(request, None).is_err());
    for wire in [
        b"HKVPA:4:1+id'".as_slice(),
        b"HKVPA:4:1+@0@'",
        b"HKVPA:4:1+@1@a:b'",
        b"HKVPA:4:1'",
        b"HKVPA:4:1+@1@a+extra'",
    ] {
        assert!(parsed(wire).decode_as::<Hkvpa1>().is_err());
        assert!(parsed(wire).decode_serde_as::<Hkvpa1>().is_err());
    }
    assert!(to_body(&Hkvpa1 { vop_id: vec![] }).is_err());
    assert!(encode(Hkvpa1 { vop_id: vec![] }, None).is_err());
    assert!(parsed(b"HKVOO:4:1+'").decode_serde_as::<Hkvoo1>().is_err());
    assert!(
        parsed(b"HIVOO:4:1:3+@1@a+@3@abc'")
            .decode_serde_as::<Hivoo1>()
            .is_err()
    );
    assert!(
        to_body(&Hivoo1 {
            vop_id: vec![0],
            disclosure: Some("x".repeat(65536))
        })
        .is_err()
    );
    assert!(parsed(b"HKVOO:4:1+'").decode_as::<Hkvoo1>().is_err());
    assert!(
        parsed(b"HIVOO:4:1:3+@1@a+@3@abc'")
            .decode_as::<Hivoo1>()
            .is_err()
    );
    assert!(
        encode(
            Hivoo1 {
                vop_id: vec![0],
                disclosure: Some("x".repeat(65536))
            },
            Some(3)
        )
        .is_err()
    );
}
