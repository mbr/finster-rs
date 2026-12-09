//! Exercises typed decoding across business segment families.

use finster::{
    business::{
        binary::Hikaz7,
        sal::{Hisal7, Hisals8, Hksal7},
    },
    parse_message,
    segments::DecodeError,
    wire::writer::MessageWriter,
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
        Err(DecodeError::Payload(_))
    ));
    for seg in [version, id] {
        assert!(matches!(
            seg.decode_as::<Hisals8>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// Rejects missing reply references and unexpected request references.
#[test]
fn checks_business_references() {
    let [missing, unexpected]: [_; 2] =
        parse_message(b"HISALS:1:8+1+2+1+J'HKSAL:2:7:1+DE89370400440532013000:COBADEFFXXX+N'")
            .expect("valid framing")
            .try_into()
            .expect("two segments");
    assert!(missing.decode_as::<Hisals8>().is_err());
    assert!(unexpected.decode_as::<Hksal7>().is_err());
}

/// Preserves binary framing and escaped text when re-encoding typed payloads.
#[test]
fn typed_segments_preserve_mixed_framing() {
    let wire = b"HISAL:2:7:1+DE89370400440532013000:COBADEFFXXX+Konto?+Karte+EUR+C:0,:EUR:20241231'HIKAZ:3:7:1+@4@a'+?'";
    let [balance, statements]: [_; 2] = parse_message(wire)
        .expect("valid segments")
        .try_into()
        .expect("two segments");
    let mut result = Vec::new();
    let mut writer = MessageWriter::new(&mut result);
    writer
        .write_payload(
            balance.seg_num(),
            balance.reference(),
            &balance.decode_as::<Hisal7>().expect("balance"),
        )
        .expect("valid balance");
    writer
        .write_payload(
            statements.seg_num(),
            statements.reference(),
            &statements.decode_as::<Hikaz7>().expect("statements"),
        )
        .expect("valid statements");
    assert_eq!(result, wire);
}
