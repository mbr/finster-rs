//! Compares generator registration bodies with literal bytes and the legacy codec.

use finster::{
    parse_message,
    security::pintan::{Hitaus1, Hitaus2, Hitaus3, Hktau1, Hktau2, Hktau3},
    segments::SegmentPayload,
    serde::{de::from_body, ser::to_body},
    wire::{ParsedSegment, writer::MessageWriter},
};
use serde::{Serialize, de::DeserializeOwned};

/// Parses exactly one framed segment.
fn parsed(wire: &[u8]) -> ParsedSegment {
    let [segment] = parse_message(wire)
        .expect("valid wire syntax")
        .try_into()
        .expect("single segment");
    segment
}

/// Crosses the codecs so matching encoder and decoder bugs cannot cancel out.
fn parity<T>(header: &[u8], body: &[u8])
where
    T: SegmentPayload + Serialize + DeserializeOwned,
    T::DecodeError: std::fmt::Debug,
{
    let wire = [header, body, b"'"].concat();
    let segment = parsed(&wire);
    let legacy = segment.decode_as::<T>().expect("legacy decode");
    assert_eq!(to_body(&legacy).expect("serde encode"), body);

    let derived = from_body::<T>(&segment).expect("serde decode");
    let mut out = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut out);
        let mut frame = match segment.reference() {
            Some(r) => writer.segment_with_reference(T::TYPE, segment.seg_num(), T::VERSION, r),
            None => writer.segment(T::TYPE, segment.seg_num(), T::VERSION),
        }
        .expect("valid header");
        derived.write(&mut frame).expect("legacy encode");
    }
    assert_eq!(out, wire);
}

/// Checks positional holes, escaped text, account layouts and versioned tails.
#[test]
fn registration_order_parity() {
    parity::<Hktau1>(b"HKTAU:8:1", b"+L+++old?+list");
    parity::<Hktau2>(
        b"HKTAU:8:2",
        b"+G+card+1+12+123::280:10020030+20240229+20251231++99999+0?+2",
    );
    parity::<Hktau2>(b"HKTAU:8:2", b"+G+card+++123::246:");
    parity::<Hktau3>(
        b"HKTAU:8:3",
        b"+G+card+++DE123:EXAMPLE1+20240229++9999999999999999999++0+xyz",
    );
    parity::<Hktau3>(b"HKTAU:8:3", b"+M");
}

/// Checks the flag ordering and card-type list offset in each version.
#[test]
fn registration_parameter_parity() {
    parity::<Hitaus1>(b"HITAUS:8:1:2", b"+99+1+2+J:N:J");
    parity::<Hitaus2>(b"HITAUS:8:2:2", b"+99+1+2+N:J:N:J:4:22");
    parity::<Hitaus3>(b"HITAUS:8:3:2", b"+99+1+2+N:J:J:N:J");
    parity::<Hitaus3>(b"HITAUS:8:3:2", b"+99+1+2+N:J:J:J:N:4:22");
}

/// Checks rejection by both body readers with an otherwise valid header.
fn rejects<T: SegmentPayload + DeserializeOwned>(wire: &[u8]) {
    let segment = parsed(wire);
    assert!(
        segment.decode_as::<T>().is_err(),
        "legacy accepted {wire:?}"
    );
    assert!(from_body::<T>(&segment).is_err(), "serde accepted {wire:?}");
}

/// Rejects invalid media, unpaired authentication fields and malformed scalars.
#[test]
fn invalid_registration_orders() {
    rejects::<Hktau1>(b"HKTAU:1:1+M'");
    rejects::<Hktau1>(b"HKTAU:1:1+G+card+++2'");
    rejects::<Hktau1>(b"HKTAU:1:1+L+@0@'");
    rejects::<Hktau2>(b"HKTAU:1:2+G+card+++123::246'");
    rejects::<Hktau2>(b"HKTAU:1:2+G+card++++20230229'");
    rejects::<Hktau3>(b"HKTAU:1:3+G+card+++DE123'");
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

/// Rejects invalid typed values rather than silently dropping unsupported data.
#[test]
fn invalid_registration_values() {
    let mut order = parsed(b"HKTAU:1:1+G+card'")
        .decode_as::<Hktau1>()
        .expect("valid order");
    order.registration.card_type = Some(2);
    assert!(to_body(&order).is_err());

    let mut params = parsed(b"HITAUS:1:3:2+1+1+4+J:N:J:N:J'")
        .decode_as::<Hitaus3>()
        .expect("valid parameters");
    params.requirements.card_types = vec![1; 100];
    assert!(to_body(&params).is_err());
}

/// Leaves type, version and direction-specific references to the caller.
#[test]
fn headers_are_not_part_of_the_body() {
    for wire in [
        b"HKEND:8:1+L'".as_slice(),
        b"HKTAU:8:2+L'",
        b"HKTAU:8:1:2+L'",
    ] {
        let segment = parsed(wire);
        assert!(segment.decode_as::<Hktau1>().is_err());
        let order = from_body::<Hktau1>(&segment).expect("valid order body");
        assert_eq!(to_body(&order).expect("order body"), b"+L");
    }
    let segment = parsed(b"HITAUS:8:1+1+1+4+J:N:J'");
    assert!(segment.decode_as::<Hitaus1>().is_err());
    assert!(from_body::<Hitaus1>(&segment).is_ok());
}
