//! Exercises typed decoding across business segment families.

use finster::{
    business::{
        Error,
        binary::Hikaz7,
        encode,
        sal::{Hisal7, Hisals8, Hksal7},
    },
    parse_message,
    segments::DecodeError,
};

/// Distinguishes invalid fields from a mismatched segment ID or version.
#[test]
fn distinguishes_malformed_from_wrong_layout() {
    let [invalid, version, id]: [_; 3] =
        parse_message(b"HISALS:1:8:1+1+2+1'HISALS:2:9+1+2+1'HIXXX:3:8+@1@J'")
            .expect("valid framing")
            .try_into()
            .expect("three segments");
    assert!(matches!(
        invalid.decode_as::<Hisals8>(),
        Err(DecodeError::Payload(Error::Invalid(_)))
    ));
    for seg in [version, id] {
        assert!(matches!(
            seg.decode_as::<Hisals8>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// Checks layout and reference before decoding an otherwise valid body.
#[test]
fn serde_checks_business_headers() {
    let [reply, missing, version, id, unexpected]: [_; 5] = parse_message(
        b"HISALS:1:8:1+1+2+1+J'HISALS:1:8+1+2+1+J'HISALS:1:7:1+1+2+1+J'HIXXX:1:8:1+1+2+1+J'HKSAL:2:7:1+DE89370400440532013000:COBADEFFXXX+N'",
    )
    .expect("valid framing")
    .try_into()
    .expect("five segments");
    assert_eq!(
        reply.decode_as::<Hisals8>().expect("legacy reply"),
        reply.decode_serde_as::<Hisals8>().expect("serde reply"),
    );
    for seg in [missing, version, id] {
        assert!(seg.decode_as::<Hisals8>().is_err());
        assert!(seg.decode_serde_as::<Hisals8>().is_err());
    }
    assert!(unexpected.decode_as::<Hksal7>().is_err());
    assert!(unexpected.decode_serde_as::<Hksal7>().is_err());
}

/// Preserves binary framing and escaped text when re-encoding typed payloads.
#[test]
fn typed_segments_preserve_mixed_framing() {
    let wire = b"HISAL:2:7:1+DE89370400440532013000:COBADEFFXXX+Konto?+Karte+EUR+C:0,:EUR:20241231'HIKAZ:3:7:1+@4@a'+?'";
    let [balance, statements]: [_; 2] = parse_message(wire)
        .expect("valid segments")
        .try_into()
        .expect("two segments");
    let mut result = encode(
        &balance.decode_as::<Hisal7>().expect("balance"),
        balance.seg_num(),
        balance.reference(),
    )
    .expect("valid balance");
    result.extend(
        encode(
            &statements.decode_as::<Hikaz7>().expect("statements"),
            statements.seg_num(),
            statements.reference(),
        )
        .expect("valid statements"),
    );
    assert_eq!(result, wire);
}
