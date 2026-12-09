//! Checks generator registration payloads against FinTS wire fixtures.

use finster::{
    field::{
        CountryCode, Iban,
        job::{JobParameters, SecurityClass},
    },
    parse_message,
    security::pintan::{
        Hitaus1, Hitaus2, Hitaus3, Hktau1, Hktau2, Hktau3,
        generator::{Medium, Registration, Requirements},
    },
    segments::{DecodeError, SegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};
use sec::Secret;

/// Parses exactly one framed segment.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid wire syntax")
        .try_into()
        .expect("single segment");
    segment
}

/// Checks canonical encoding and returns the decoded fields for inspection.
fn round_trip<T: SegmentPayload>(wire: &[u8]) -> T {
    let segment = parsed(wire);
    let value = segment.decode_as::<T>().expect("valid fixture");
    let mut out = Vec::new();
    MessageWriter::new(&mut out)
        .write_payload(segment.seg_num(), segment.reference(), &value)
        .expect("valid encoding");
    assert_eq!(out, wire);
    value
}

/// Checks positional holes, escaped text, account layouts and versioned tails.
#[test]
fn registration_orders() {
    let r = round_trip::<Hktau1>(b"HKTAU:8:1+L+++old?+list'").registration;
    assert_eq!(r.medium, Medium::List);
    assert_eq!(r.list.as_deref(), Some("old+list"));
    let r = round_trip::<Hktau2>(
        b"HKTAU:8:2+G+card+1+12+123::280:10020030+20240229+20251231++99999+0?+2'",
    )
    .registration;
    assert_eq!(r.atc, Some(99_999));
    assert_eq!(
        r.account.and_then(|a| a.bank).map(|b| b.country),
        Some(CountryCode::GERMANY)
    );
    assert_eq!(r.valid_from.expect("date").day(), 29);
    let r = round_trip::<Hktau3>(
        b"HKTAU:8:3+G+card+++DE123:EXAMPLE1+20240229++9999999999999999999++0+xyz'",
    )
    .registration;
    assert_eq!(r.iccsn, Some(9_999_999_999_999_999_999));
    assert_eq!(
        r.account
            .as_ref()
            .and_then(|a| a.iban.as_ref())
            .map(Iban::as_str),
        Some("DE123")
    );
    round_trip::<Hktau2>(b"HKTAU:8:2+G+card+++123::246:'");
    round_trip::<Hktau3>(b"HKTAU:8:3+G+card+++::123::246:'");
    round_trip::<Hktau3>(b"HKTAU:8:3+M'");
}

/// Checks the flag ordering and card-type list offset in each version.
#[test]
fn registration_parameters() {
    let p1 = round_trip::<Hitaus1>(b"HITAUS:8:1:2+99+1+2+J:N:J'");
    assert_eq!(p1.job.max_orders(), 99);
    assert!(p1.requirements.atc_tan);
    assert!(p1.requirements.card_types.is_empty());
    let p2 = round_trip::<Hitaus2>(b"HITAUS:8:2:2+99+1+2+N:J:N:J:4:22'");
    assert!(!p2.requirements.atc_tan);
    assert_eq!(p2.requirements.card_types, [4, 22]);
    let p3 = round_trip::<Hitaus3>(b"HITAUS:8:3:2+99+1+2+N:J:J:J:N:4:22'");
    assert!(p3.requirements.atc_tan);
    assert_eq!(p3.requirements.card_types, [4, 22]);
    round_trip::<Hitaus3>(b"HITAUS:8:3:2+99+1+2+N:J:J:N:J'");
}

/// Checks rejection of a malformed payload with an otherwise valid header.
fn rejects<T: SegmentPayload>(wire: &[u8]) {
    assert!(
        matches!(parsed(wire).decode_as::<T>(), Err(DecodeError::Payload(_))),
        "{wire:?}"
    );
}

/// Rejects invalid media, unpaired authentication fields and malformed scalars.
#[test]
fn invalid_registration_orders() {
    rejects::<Hktau1>(b"HKTAU:1:1+G'");
    rejects::<Hktau1>(b"HKTAU:1:1+M'");
    rejects::<Hktau1>(b"HKTAU:1:1+L+card'");
    rejects::<Hktau1>(b"HKTAU:1:1+G+card+++2'");
    rejects::<Hktau1>(b"HKTAU:1:1+L+@0@'");
    rejects::<Hktau2>(b"HKTAU:1:2+G+card+++abc::280'");
    rejects::<Hktau2>(b"HKTAU:1:2+G+card+++123::246'");
    rejects::<Hktau2>(b"HKTAU:1:2+G+card++++20230229'");
    rejects::<Hktau3>(b"HKTAU:1:3+G+card+++IBAN'");
    rejects::<Hktau3>(b"HKTAU:1:3+G+card+++::123::246'");
    rejects::<Hktau3>(b"HKTAU:1:3+G+card+++DE123'");
    rejects::<Hktau3>(b"HKTAU:1:3+G+card++++20230229'");
    rejects::<Hktau3>(b"HKTAU:1:3+G+card++++++01'");
}

/// Rejects wrong flag counts and card-type lists inconsistent with their flag.
#[test]
fn invalid_registration_parameters() {
    rejects::<Hitaus1>(b"HITAUS:1:1:2+1+1+4+J:N:J:J'");
    rejects::<Hitaus2>(b"HITAUS:1:2:2+1+1+4+J:N:J:J'");
    rejects::<Hitaus2>(b"HITAUS:1:2:2+1+1+4+J:N:J:J:01'");
    rejects::<Hitaus3>(b"HITAUS:1:3:2+1+1+4+J:N:J:N:J:11'");
    rejects::<Hitaus3>(b"HITAUS:1:3:2+1+1+4+J:N:J:J:X:11'");
}

/// Keeps the previous message intact when an order contains a newer version's field.
#[test]
fn writes_sparse_order_atomically() {
    let mut order = Hktau1 {
        registration: Registration {
            medium: Medium::Generator,
            card: Some("K:1".into()),
            sequence: None,
            card_type: None,
            account: None,
            valid_from: None,
            valid_until: None,
            iccsn: None,
            list: None,
            atc: Some(0),
            tan: Some(Secret::new("T+1".into())),
        },
    };
    let mut out = Vec::new();
    let mut writer = MessageWriter::new(&mut out);
    writer.write_payload(3, None, &order).expect("valid order");
    order.registration.card_type = Some(2);
    assert!(writer.write_payload(4, None, &order).is_err());
    assert_eq!(out, b"HKTAU:3:1+G+K?:1+++0+T?+1'");
}

/// Rejects an excessive card-type list without appending a partial segment.
#[test]
fn writes_parameters_atomically() {
    let mut params = Hitaus3 {
        job: JobParameters::new(2, 1, SecurityClass::NoService).expect("valid limits"),
        requirements: Requirements {
            list: false,
            sequence: true,
            atc_tan: false,
            account: true,
            card_types: vec![3, 4],
        },
    };
    let mut out = Vec::new();
    let mut writer = MessageWriter::new(&mut out);
    writer
        .write_payload(9, Some(2), &params)
        .expect("valid parameters");
    params.requirements.card_types = vec![1; 100];
    assert!(writer.write_payload(10, Some(2), &params).is_err());
    assert_eq!(out, b"HITAUS:9:3:2+2+1+0+N:J:N:J:J:3:4'");
}

/// Rejects mismatched segment identities and direction-specific references.
#[test]
fn invalid_headers() {
    for wire in [b"HKEND:8:1+L'".as_slice(), b"HKTAU:8:2+L'", b"HKTAU:1:4+G'"] {
        assert!(matches!(
            parsed(wire).decode_as::<Hktau1>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
    assert!(parsed(b"HKTAU:8:1:2+L'").decode_as::<Hktau1>().is_err());
    assert!(
        parsed(b"HITAUS:8:1+1+1+4+J:N:J'")
            .decode_as::<Hitaus1>()
            .is_err()
    );
}
