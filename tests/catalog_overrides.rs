//! Checks reviewed GV restrictions independently of generated smoke fixtures.

use finster::{
    parse_message,
    schema::{Body, Error, layouts::HkkaaV1},
};

/// Dispatches a single syntactically valid packet through generated schemas.
fn decode(wire: &[u8]) -> Result<Option<Body>, Error> {
    let segments = parse_message(wire).expect("valid framing");
    Body::decode(&segments[0])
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
        let typed = HkkaaV1 {
            dokumentid: None,
            formattyp: Some(format.into()),
            alle_dokumente: Some("1".into()),
            maximale_anzahl_eintraege: Some(limit),
            aufsetzpunkt: None,
        };
        let encoded = Body::new(typed).encode(1, None);
        if valid {
            assert!(matches!(decode(wire.as_bytes()), Ok(Some(_))));
            assert_eq!(encoded.expect("permitted fields"), wire.as_bytes());
        } else {
            assert!(decode(wire.as_bytes()).is_err());
            assert!(encoded.is_err());
        }
    }
}

/// Checks GV dictionary domains and the narrower segment-specific constraints.
#[test]
fn distinguishes_numeric_width_from_value_and_prose_from_general_codes() {
    for (good, bad) in [
        ("HIPKB:4:1:3+++90'", "HIPKB:4:1:3+++91'"),
        (
            "HIFPB:4:1:3+App+Vendor+ID+9'",
            "HIFPB:4:1:3+App+Vendor+ID+1'",
        ),
        ("HIKAU:4:1:3+1+2+J'", "HIKAU:4:1:3+1+3+J'"),
        ("HIKAU:4:2:3+1+0+J'", "HIKAU:4:2:3+1+X+J'"),
        ("HIKAU:4:3:3+1+1+J'", "HIKAU:4:3:3+1+9+J'"),
        (
            "HKPVL:3:1++Name+Registration+9'",
            "HKPVL:3:1++Name+Registration+4'",
        ),
        ("HKWEK:3:1+3+Text'", "HKWEK:3:1+4+Text'"),
        (
            "HKDSW:3:1+++1,:EUR+++++++MD06++ID'",
            "HKDSW:3:1+++1,:EUR+++++++MD09++ID'",
        ),
        (
            "HKDSW:3:1+++1,:EUR+++++++MD01++ID'",
            "HKDSW:3:1+++0,:EUR+++++++MD01++ID'",
        ),
    ] {
        assert!(matches!(decode(good.as_bytes()), Ok(Some(_))), "{good}");
        assert!(decode(bad.as_bytes()).is_err(), "{bad}");
    }
}
