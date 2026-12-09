//! Cross-checks simple parameter layouts against Formals and GV chapter C.

use finster::{
    catalog::{
        CatalogError,
        parameters::{self, Hikifs2},
    },
    field::job::{JobParameters, SecurityClass},
    parse_message,
    segments::{DecodeError, SegmentPayload},
    serde::de::from_body,
    wire::writer::MessageWriter,
};

/// Parses a fixture and checks its header against the requested layout.
fn decode<T: SegmentPayload<DecodeError = CatalogError>>(
    wire: &[u8],
) -> Result<T, DecodeError<CatalogError>> {
    parse_message(wire).expect("valid wire grammar")[0].decode_as::<T>()
}

#[test]
fn decodes_formals_example_with_reference() {
    let wire = b"HIKIFS:14:2:5+1+2+1'";
    let expected = Hikifs2 {
        common: JobParameters::new(1, 2, SecurityClass::Authentication).expect("valid limits"),
    };
    assert_eq!(decode::<Hikifs2>(wire).expect("valid parameters"), expected);
    assert_eq!(
        expected.encode(14, Some(5)).expect("valid parameters"),
        wire
    );
}

/// Encodes a concrete catalog payload with its number and optional reference.
type Encoder<T> = fn(&T, u16, Option<u16>) -> Result<Vec<u8>, CatalogError>;

/// Verifies a four-row HKVVB-referenced GV table against its concrete codec.
fn check_layout<T>(key: &str, encode: Encoder<T>)
where
    T: SegmentPayload<DecodeError = CatalogError>
        + serde::de::DeserializeOwned
        + serde::Serialize
        + std::fmt::Debug
        + PartialEq,
{
    let (id, version) = key.split_at(6);
    let body = format!("{id}:1:{version}:2+999+3+4");
    let wire = format!("{body}'");
    let p = decode::<T>(wire.as_bytes()).expect("valid limits");
    let legacy = encode(&p, 1, Some(2)).expect("valid header");
    let mut framed = Vec::new();
    let mut writer = MessageWriter::new(&mut framed);
    assert!(writer.write_payload(1, None, &p).is_err(), "{key}");
    writer
        .write_payload(1, Some(2), &p)
        .expect("encode parameters");
    assert_eq!(framed, legacy, "{key}");
    assert_eq!(framed, wire.as_bytes(), "{key}");
    let parsed = parse_message(&framed).expect("valid Serde wire");
    assert_eq!(
        parsed[0].decode_serde_as::<T>().expect("decode parameters"),
        p
    );
    assert_eq!(encode(&p, 1, None), Err(CatalogError), "{key}");
    for invalid in [format!("{id}:1:{version}+999+3+4'"), format!("{body}+'")] {
        let parsed = parse_message(invalid.as_bytes()).expect("valid wire syntax");
        assert!(parsed[0].decode_serde_as::<T>().is_err(), "{invalid}");
        assert!(
            matches!(
                decode::<T>(invalid.as_bytes()),
                Err(DecodeError::Payload(CatalogError))
            ),
            "{invalid}"
        );
    }
}

/// Selects each independently enumerated layout by its concrete payload name.
macro_rules! check_layouts {
    ($($name:ident),+) => {$(check_layout(&stringify!($name).to_ascii_uppercase(), parameters::$name::encode);)+};
}

#[test]
fn complete_common_only_layouts_reject_an_extra_group() {
    check_layouts!(
        Hiadrs1, Hiapes1, Hiazks2, Hibmls1, Hibvbs1, Hibvds1, Hiccss1, Hicmls1, Hicvas1, Hicves1,
        Hidmls1, Hifdbs3, Hifgbs4, Hifgps4, Hifgws4, Hifpws4, Hifras1, Hifrds2, Hifrls1, Hifrns1,
        Hiinfs4, Hikaus1, Hikaus2, Hikaus3, Hikdds1, Hikias4, Hikifs2, Hikifs3, Hipbas1, Hipcrs1,
        Hipcrs2, Hiqtgs1, Hiszts1, Hitmvs3, Hizdls1
    );
}

#[test]
fn rejects_numeric_shape_domain_and_encoding_errors() {
    for body in [
        "1+2", "1+2+", "1+2+5", "1+4+1", "01+2+1", "1000+0+1", "@1@1+2+1", "1+2:0+1", "1+2+A",
    ] {
        let wire = format!("HIKIFS:1:2:5+{body}'");
        let parsed = parse_message(wire.as_bytes()).expect("valid wire syntax");
        assert!(from_body::<Hikifs2>(&parsed[0]).is_err(), "{body}");
        assert!(
            matches!(
                decode::<Hikifs2>(wire.as_bytes()),
                Err(DecodeError::Payload(CatalogError))
            ),
            "{body}"
        );
    }
    assert!(JobParameters::new(1000, 0, SecurityClass::NoService).is_err());
    for wire in [b"HIKIFS:1:99+1+2+1'".as_slice(), b"HISALS:1:6+1+2+1'"] {
        assert!(matches!(
            decode::<Hikifs2>(wire),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}
