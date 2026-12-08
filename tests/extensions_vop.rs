//! Original wire fixtures for FinTS 3.0 VOP C.10.7.

use finster::{
    extensions::{
        decode,
        vop::{
            Hivoo, Hkvoo, Hkvpa, Hkvpp,
            parameters::{Hivoos, Hivpas, Hivpps},
            result::Hivpp,
        },
    },
    segments::{Segment, SegmentPayload},
    wire::writer::{MessageWriter, WriteError},
};

/// Encodes one typed segment with a stable fixture number.
fn encode<T: SegmentPayload>(body: T) -> Result<Vec<u8>, WriteError> {
    let mut bytes = vec![];
    Segment::new(4, body).write_to(&mut MessageWriter::new(&mut bytes))?;
    Ok(bytes)
}

/// Verifies layout, encoding, and the typed interpretation independently.
#[test]
fn verification_and_opt_out_orders_match_original_wire() {
    let request = Hkvpp {
        report_descriptors: vec!["urn:example:a".into(), "urn:example:b".into()],
        polling_id: Some(vec![0xff, b'+', b'\'']),
        max_entries: None,
        continuation: Some("n+2".into()),
    };
    let wire = b"HKVPP:4:1+urn?:example?:a:urn?:example?:b+@3@\xff+'++n?+2'";
    assert_eq!(decode::<Hkvpp>(wire).expect("poll"), request);
    assert_eq!(encode(request).expect("encode poll"), wire);

    let wire = b"HKVPP:4:1+urn?:example+++cursor'";
    let request = decode::<Hkvpp>(wire).expect("continuation without polling ID");
    assert!(request.polling_id.is_none());
    assert_eq!(encode(request).expect("encode continuation"), wire);

    let wire = b"HKVPP:4:1+r++9999'";
    let page = decode::<Hkvpp>(wire).expect("page size without continuation");
    assert_eq!(page.max_entries, Some(9999));
    assert_eq!(encode(page).expect("encode page size"), wire);

    let id = vec![0, b':', b'@'];
    let confirmation = Hkvpa { vop_id: id.clone() };
    let wire = b"HKVPA:4:1+@3@\0:@'";
    assert_eq!(decode::<Hkvpa>(wire).expect("confirmation"), confirmation);
    assert_eq!(encode(confirmation).expect("encode confirmation"), wire);
    assert_eq!(decode::<Hkvoo>(b"HKVOO:4:1'").expect("opt out"), Hkvoo);
    assert_eq!(encode(Hkvoo).expect("encode opt out"), b"HKVOO:4:1'");
    let response = Hivoo {
        vop_id: id,
        disclosure: Some("Pr\u{fc}fen: A+B".into()),
    };
    assert_eq!(
        decode::<Hivoo>(b"HIVOO:4:1:3+@3@\0:@+Pr\xfcfen?: A?+B'").expect("response"),
        response
    );
    assert_eq!(
        encode(response).expect("encode response"),
        b"HIVOO:4:1+@3@\0:@+Pr\xfcfen?: A?+B'"
    );
}

/// Exercises public decoding and encoding of bank result and parameter groups.
#[test]
fn bank_payloads_preserve_parameter_lists_and_polling_positions() {
    let poll = b"HIVPP:4:1+++@2@id+++++3'";
    assert_eq!(
        encode(decode::<Hivpp>(poll).expect("polling result")).expect("encode result"),
        poll
    );
    let check = b"HIVPPS:4:1+5+1+3+250:J:S:N:J:urn?:a;urn?:b:HKCCS:HKCCM'";
    assert_eq!(
        encode(decode::<Hivpps>(check).expect("check parameters")).expect("encode parameters"),
        check
    );
    let execute = b"HIVPAS:4:1+9+2+4'";
    assert_eq!(
        encode(decode::<Hivpas>(execute).expect("execution parameters"))
            .expect("encode parameters"),
        execute
    );
    let opt_out = b"HIVOOS:4:1+1+0+0+N:HKCCM'";
    assert_eq!(
        encode(decode::<Hivoos>(opt_out).expect("opt-out parameters")).expect("encode parameters"),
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
        assert!(decode::<Hkvpp>(wire).is_err(), "{wire:?}");
    }
    let mut request = Hkvpp {
        report_descriptors: vec!["R".into(); 100],
        polling_id: None,
        max_entries: None,
        continuation: None,
    };
    assert!(encode(request.clone()).is_err());
    request.report_descriptors = vec!["a".repeat(257)];
    assert!(encode(request).is_err());
    for wire in [
        b"HKVPA:4:1+id'".as_slice(),
        b"HKVPA:4:1+@0@'",
        b"HKVPA:4:1+@1@a:b'",
        b"HKVPA:4:1'",
        b"HKVPA:4:1+@1@a+extra'",
    ] {
        assert!(decode::<Hkvpa>(wire).is_err());
    }
    assert!(encode(Hkvpa { vop_id: vec![] }).is_err());
    assert!(decode::<Hkvoo>(b"HKVOO:4:1+'").is_err());
    assert!(decode::<Hivoo>(b"HIVOO:4:1+@1@a+@3@abc'").is_err());
    assert!(
        encode(Hivoo {
            vop_id: vec![0],
            disclosure: Some("x".repeat(65536))
        })
        .is_err()
    );
}
