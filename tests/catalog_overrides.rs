//! Checks reviewed GV restrictions independently of generated smoke fixtures.

use finster::{
    parse_message,
    schema::layouts::{Hifpb1, Hikau1, Hikau2, Hikau3, Hipkb1, Hkdsw1, Hkkaa1, Hkpvl1, Hkwek1},
    segments::{DecodeError, SegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Parses a single syntactically valid packet.
fn segment(wire: &str) -> ParsedSegment {
    parse_message(wire.as_bytes())
        .expect("valid framing")
        .pop()
        .expect("segment")
}

/// GV PDF p376 permits format types 1-7 and 9 and a strictly positive limit.
#[test]
fn checks_sparse_code_ranges_and_positive_limits_on_both_paths() {
    for (format, limit, valid) in [
        ("7", 1, true),
        ("9", 9999, true),
        ("8", 1, false),
        ("9", 0, false),
    ] {
        let wire = format!("HKKAA:1:1++{format}+1+{limit}'");
        let typed = Hkkaa1 {
            dokumentid: None,
            formattyp: Some(format.into()),
            alle_dokumente: Some("1".into()),
            maximale_anzahl_eintraege: Some(limit),
            aufsetzpunkt: None,
        };
        let mut bytes = Vec::new();
        let encoded = typed.encode(&mut MessageWriter::new(&mut bytes), 1, None);
        let decoded = segment(&wire).decode_as::<Hkkaa1>();
        if valid {
            assert!(decoded.is_ok());
            encoded.expect("permitted fields");
            assert_eq!(bytes, wire.as_bytes());
        } else {
            assert!(matches!(decoded, Err(DecodeError::Payload(_))));
            assert!(encoded.is_err());
        }
    }
}

/// Checks GV dictionary domains and the narrower segment-specific constraints.
#[test]
fn distinguishes_numeric_width_from_value_and_prose_from_general_codes() {
    fn check<T: SegmentPayload>(good: &str, bad: &str) {
        assert!(segment(good).decode_as::<T>().is_ok(), "{good}");
        assert!(
            matches!(segment(bad).decode_as::<T>(), Err(DecodeError::Payload(_))),
            "{bad}"
        );
    }
    check::<Hipkb1>("HIPKB:4:1:3+++90'", "HIPKB:4:1:3+++91'");
    check::<Hifpb1>(
        "HIFPB:4:1:3+App+Vendor+ID+9'",
        "HIFPB:4:1:3+App+Vendor+ID+1'",
    );
    check::<Hikau1>("HIKAU:4:1:3+1+2+J'", "HIKAU:4:1:3+1+3+J'");
    check::<Hikau2>("HIKAU:4:2:3+1+0+J'", "HIKAU:4:2:3+1+X+J'");
    check::<Hikau3>("HIKAU:4:3:3+1+1+J'", "HIKAU:4:3:3+1+9+J'");
    check::<Hkpvl1>(
        "HKPVL:3:1++Name+Registration+9'",
        "HKPVL:3:1++Name+Registration+4'",
    );
    check::<Hkwek1>("HKWEK:3:1+3+Text'", "HKWEK:3:1+4+Text'");
    check::<Hkdsw1>(
        "HKDSW:3:1+++1,:EUR+++++++MD06++ID'",
        "HKDSW:3:1+++1,:EUR+++++++MD09++ID'",
    );
    check::<Hkdsw1>(
        "HKDSW:3:1+++1,:EUR+++++++MD01++ID'",
        "HKDSW:3:1+++0,:EUR+++++++MD01++ID'",
    );
}
