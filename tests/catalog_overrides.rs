//! Checks reviewed GV restrictions independently of generated smoke fixtures.

use finster::{
    parse_message,
    schema::layouts::{Hifpb1, Hikau1, Hikau2, Hikau3, Hipkb1, Hkdsw1, Hkkaa1, Hkpvl1, Hkwek1},
    segments::{DecodeError, SegmentPayload},
    serde::{de::from_body, ser::to_body},
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WriteError},
    },
};
use serde::{Serialize, de::DeserializeOwned};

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
        let segment = segment(&wire);
        let decoded = segment.decode_as::<Hkkaa1>();
        let serde_decoded = from_body::<Hkkaa1>(&segment);
        let serde_encoded = to_body(&typed);
        if valid {
            assert_eq!(
                to_body(&decoded.expect("legacy fields")).expect("Serde encode"),
                body(&wire)
            );
            assert_eq!(
                to_body(&serde_decoded.expect("Serde fields")).expect("Serde encode"),
                body(&wire)
            );
            assert_eq!(serde_encoded.expect("Serde body"), body(&wire));
            encoded.expect("permitted fields");
            assert_eq!(bytes, wire.as_bytes());
        } else {
            assert!(matches!(decoded, Err(DecodeError::Payload(_))));
            assert!(encoded.is_err());
            assert!(serde_encoded.is_err());
            assert!(serde_decoded.is_err());
        }
    }
}

/// Selects the exact encoded body from a literal segment fixture.
fn body(wire: &str) -> &[u8] {
    &wire.as_bytes()[wire.find('+').expect("nonempty body")..wire.len() - 1]
}

/// Writes a concrete schema layout through the legacy codec.
type Encoder<T> = fn(&T, &mut MessageWriter<'_>, u16, Option<u16>) -> Result<(), WriteError>;

/// Checks GV dictionary domains and the narrower segment-specific constraints.
#[test]
fn distinguishes_numeric_width_from_value_and_prose_from_general_codes() {
    /// Crosses codecs for the valid fixture and checks both reject the invalid one.
    fn check<T>(good: &str, bad: &str, encode: Encoder<T>)
    where
        T: SegmentPayload<DecodeError = finster::schema::Error> + Serialize + DeserializeOwned,
    {
        let parsed = segment(good);
        let old = parsed.decode_as::<T>().expect("legacy fields");
        let new = parsed.decode_serde_as::<T>().expect("Serde fields");
        assert_eq!(to_body(&old).expect("legacy value via Serde"), body(good));
        let mut bytes = Vec::new();
        encode(
            &new,
            &mut MessageWriter::new(&mut bytes),
            parsed.seg_num(),
            parsed.reference(),
        )
        .expect("Serde value via legacy");
        assert_eq!(bytes, good.as_bytes());
        assert!(from_body::<T>(&segment(bad)).is_err());
        assert!(
            matches!(segment(bad).decode_as::<T>(), Err(DecodeError::Payload(_))),
            "{bad}"
        );
    }
    check("HIPKB:4:1:3+++90'", "HIPKB:4:1:3+++91'", Hipkb1::encode);
    check(
        "HIFPB:4:1:3+App+Vendor+ID+9'",
        "HIFPB:4:1:3+App+Vendor+ID+1'",
        Hifpb1::encode,
    );
    check("HIKAU:4:1:3+1+2+J'", "HIKAU:4:1:3+1+3+J'", Hikau1::encode);
    check("HIKAU:4:2:3+1+0+J'", "HIKAU:4:2:3+1+X+J'", Hikau2::encode);
    check("HIKAU:4:3:3+1+1+J'", "HIKAU:4:3:3+1+9+J'", Hikau3::encode);
    check(
        "HKPVL:3:1++Name+Registration+9'",
        "HKPVL:3:1++Name+Registration+4'",
        Hkpvl1::encode,
    );
    check("HKWEK:3:1+3+Text'", "HKWEK:3:1+4+Text'", Hkwek1::encode);
    check(
        "HKDSW:3:1+++1,:EUR+++++++MD06++ID'",
        "HKDSW:3:1+++1,:EUR+++++++MD09++ID'",
        Hkdsw1::encode,
    );
    check(
        "HKDSW:3:1+++1,:EUR+++++++MD01++ID'",
        "HKDSW:3:1+++0,:EUR+++++++MD01++ID'",
        Hkdsw1::encode,
    );
}
