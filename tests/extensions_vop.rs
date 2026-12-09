//! Original wire fixtures for FinTS 3.0 VOP C.10.7.

#[path = "extensions/fixture.rs"]
mod fixture;
#[path = "extensions/parameters.rs"]
mod parameters;
#[path = "extensions/result.rs"]
mod result;

use std::fmt::Debug;

use finster::{
    extensions::vop::{
        Hivoo1, Hkvoo1, Hkvpa1, Hkvpp1,
        parameters::{Hivoos1, Hivpas1, Hivpps1, ReportDelivery},
        result::Hivpp1,
    },
    field::job::{JobParameters, SecurityClass},
    segments::SegmentPayload,
    wire::writer::{MessageWriter, WriteError},
};
use fixture::parsed;

/// Encodes one typed segment with a stable fixture number.
fn encode<T: SegmentPayload>(body: &T, reference: Option<u16>) -> Result<Vec<u8>, WriteError> {
    let mut bytes = Vec::new();
    MessageWriter::new(&mut bytes).write_payload(4, reference, body)?;
    Ok(bytes)
}

/// Checks decoding against the typed value and encoding against literal bytes.
fn check<T: Debug + PartialEq + SegmentPayload>(value: &T, reference: Option<u16>, wire: &[u8]) {
    assert_eq!(
        &parsed(wire).decode_as::<T>().expect("valid fixture"),
        value
    );
    assert_eq!(encode(value, reference).expect("valid payload"), wire);
}

/// Checks report repetitions, page boundaries, and omitted polling fields.
#[test]
fn verification_requests_match_original_wire() {
    let mut request = Hkvpp1 {
        report_descriptors: vec!["urn:example:a".into(), "urn:example:b".into()],
        polling_id: Some(vec![0xff, b'+', b'\'']),
        max_entries: None,
        continuation: Some("n+2".into()),
    };
    check(
        &request,
        None,
        b"HKVPP:4:1+urn?:example?:a:urn?:example?:b+@3@\xff+'++n?+2'",
    );
    request.polling_id = None;
    check(
        &request,
        None,
        b"HKVPP:4:1+urn?:example?:a:urn?:example?:b+++n?+2'",
    );
    request.report_descriptors = vec!["r".into()];
    request.continuation = None;
    check(&request, None, b"HKVPP:4:1+r'");
    request.max_entries = Some(9999);
    check(&request, None, b"HKVPP:4:1+r++9999'");
}

/// Checks binary ID framing, Latin-1 disclosures, and optional references.
#[test]
fn confirmation_and_opt_out_match_original_wire() {
    let id = vec![0, b':', b'@'];
    check(&Hkvpa1 { vop_id: id.clone() }, None, b"HKVPA:4:1+@3@\0:@'");
    check(&Hkvoo1, None, b"HKVOO:4:1'");
    check(&Hkvoo1, Some(3), b"HKVOO:4:1:3'");
    let mut response = Hivoo1 {
        vop_id: id,
        disclosure: None,
    };
    check(&response, None, b"HIVOO:4:1+@3@\0:@'");
    response.disclosure = Some("Pr\u{fc}fen: A+B".into());
    check(&response, Some(3), b"HIVOO:4:1:3+@3@\0:@+Pr\xfcfen?: A?+B'");
}

/// Exercises public decoding and encoding of bank result and parameter groups.
#[test]
fn bank_payloads_preserve_parameter_lists_and_polling_positions() {
    check(
        &Hivpp1 {
            vop_id: None,
            expiry: None,
            polling_id: Some(b"id".to_vec()),
            result: None,
            disclosure: None,
            wait_seconds: Some(3),
        },
        Some(3),
        b"HIVPP:4:1:3+++@2@id+++++3'",
    );
    check(
        &Hivpps1 {
            job: JobParameters::new(5, 1, SecurityClass::AdvancedNonRepudiation)
                .expect("valid job"),
            max_transactions: 250,
            structured_disclosure: true,
            delivery: ReportDelivery::Incremental,
            single_order_batches: false,
            allow_entry_count: true,
            report_formats: "urn:a;urn:b".into(),
            payment_orders: vec!["HKCCS".into(), "HKCCM".into()],
        },
        Some(3),
        b"HIVPPS:4:1:3+5+1+3+250:J:S:N:J:urn?:a;urn?:b:HKCCS:HKCCM'",
    );
    check(
        &Hivpas1 {
            job: JobParameters::new(9, 2, SecurityClass::CertifiedNonRepudiation)
                .expect("valid job"),
        },
        Some(3),
        b"HIVPAS:4:1:3+9+2+4'",
    );
    check(
        &Hivoos1 {
            job: JobParameters::new(1, 0, SecurityClass::NoService).expect("valid job"),
            structured_disclosure: false,
            payment_orders: vec!["HKCCM".into()],
        },
        Some(3),
        b"HIVOOS:4:1:3+1+0+0+N:HKCCM'",
    );
}

/// Rejects malformed local dependencies, framing, counts, and field widths.
#[test]
fn rejects_invalid_orders() {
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
    }
    let mut request = Hkvpp1 {
        report_descriptors: vec!["R".into(); 100],
        polling_id: None,
        max_entries: None,
        continuation: None,
    };
    assert!(encode(&request, None).is_err());
    request.report_descriptors = vec!["a".repeat(257)];
    assert!(encode(&request, None).is_err());
    for wire in [
        b"HKVPA:4:1+id'".as_slice(),
        b"HKVPA:4:1+@0@'",
        b"HKVPA:4:1+@1@a:b'",
        b"HKVPA:4:1'",
        b"HKVPA:4:1+@1@a+extra'",
    ] {
        assert!(parsed(wire).decode_as::<Hkvpa1>().is_err(), "{wire:?}");
    }
    assert!(encode(&Hkvpa1 { vop_id: vec![] }, None).is_err());
    assert!(parsed(b"HKVOO:4:1+'").decode_as::<Hkvoo1>().is_err());
    assert!(
        parsed(b"HIVOO:4:1:3+@1@a+@3@abc'")
            .decode_as::<Hivoo1>()
            .is_err()
    );
    assert!(
        encode(
            &Hivoo1 {
                vop_id: vec![0],
                disclosure: Some("x".repeat(65536))
            },
            Some(3)
        )
        .is_err()
    );
}
