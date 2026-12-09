//! Exercises explicit concrete decoding in a message containing unknown layouts.

use finster::{
    administration::feedback::Hirms2,
    business::sal::Hksal6,
    catalog::parameters::Hiadrs1,
    extensions::vop::parameters::Hivpas1,
    parse_message,
    schema::layouts::Hkdvk2,
    security::{
        legacy_mobile::{Hkmtb1, Hkmtb2, Hkmts1, Hkmts2},
        mobile::{Hkmtb3, Hkmts3},
        pintan::Hkpae1,
    },
    segments::{DecodeError, SegmentPayload},
    wire::{ParsedSegment, writer::MessageWriter},
};

/// Checks that decoding and writing a concrete payload preserves its wire form.
fn round_trip<T: SegmentPayload>(raw: &ParsedSegment, expected: &[u8]) -> T
where
    T::DecodeError: std::fmt::Debug,
{
    let body = raw.decode_as::<T>().expect("valid payload");
    let mut bytes = Vec::new();
    let mut writer = MessageWriter::new(&mut bytes);
    let mut segment = match raw.reference() {
        Some(reference) => {
            writer.segment_with_reference(T::TYPE, raw.seg_num(), T::VERSION, reference)
        }
        None => writer.segment(T::TYPE, raw.seg_num(), T::VERSION),
    }
    .expect("valid header");
    body.write(&mut segment).expect("valid payload");
    drop(segment);
    assert_eq!(bytes, expected);
    body
}

/// Checks explicit selection across families without losing unselected segments.
#[test]
fn decodes_mixed_families_and_keeps_unrecognized_layouts_in_place() {
    let wires: &[&[u8]] = &[
        b"HIRMS:1:2:5+0010::private-text'",
        b"HIRMS:2:99:5++@4@a'+b'",
        b"HKSAL:3:6+1234567::280:10020030+N'",
        b"HKPAE:4:1+123456'",
        b"HIVPAS:5:1:3+999+3+4'",
        b"HIADRS:6:1:2+1+0+0'",
        b"XLOCAL:7:1+private-text'",
        b"HKDVK:8:2+CHF+EUR'",
    ];
    let segments = parse_message(&wires.concat()).expect("valid mixed message");
    let [
        admin,
        newer,
        business,
        security,
        extension,
        catalog,
        private,
        schema,
    ] = segments.as_slice()
    else {
        panic!("expected one result per input segment");
    };
    let feedback = round_trip::<Hirms2>(admin, wires[0]);
    assert_eq!(feedback.entries[0].message.text(), Some("private-text"));
    assert!(matches!(
        newer.decode_as::<Hirms2>(),
        Err(DecodeError::WrongLayout {
            actual_version: 99,
            ..
        })
    ));
    assert_eq!(newer.seg_num(), 2);
    assert_eq!(newer.reference(), Some(5));
    assert!(newer.deg(0).expect("omitted group position").0.is_empty());
    assert_eq!(newer.de(1, 0), Some(b"a'+b".as_slice()));
    assert!(newer.is_binary(1, 0));
    round_trip::<Hksal6>(business, wires[2]);
    round_trip::<Hkpae1>(security, wires[3]);
    round_trip::<Hivpas1>(extension, wires[4]);
    round_trip::<Hiadrs1>(catalog, wires[5]);
    assert!(
        matches!(private.decode_as::<Hkpae1>(), Err(DecodeError::WrongLayout { actual_id, .. }) if actual_id == "XLOCAL")
    );
    assert_eq!(private.de(0, 0), Some(b"private-text".as_slice()));
    let rates = round_trip::<Hkdvk2>(schema, wires[7]);
    assert_eq!(rates.abrechnungswaehrung.as_str(), "EUR");
    let debug = format!("{segments:#?}");
    assert!(!debug.contains("123456"));
    assert!(!debug.contains("private-text"));
}

/// Alternative charge arrangements must not re-encode under the base ID.
#[test]
fn aliases_decode_to_their_own_payloads() {
    macro_rules! check {
        ($name:ident, $wire:literal) => {{
            let segments = parse_message($wire).expect("valid alternative arrangement");
            round_trip::<$name>(&segments[0], $wire);
        }};
    }
    check!(Hkmts1, b"HKMTS:5:1+00123+name+::000123::280:12345678'");
    check!(Hkmts2, b"HKMTS:5:2+00123+name'");
    check!(Hkmts3, b"HKMTS:1:3+B++wallet++N'");
    check!(Hkmtb1, b"HKMTB:5:1+123+old+new'");
    check!(Hkmtb2, b"HKMTB:5:2+123+old+new'");
    check!(Hkmtb3, b"HKMTB:1:3+B++old+new'");
}

/// Separates wire errors from opt-in payload validation failures.
#[test]
fn distinguishes_wire_errors_from_rejected_supported_payloads() {
    let segments = parse_message(b"XLOCAL:1:1'HIRMS:2:2:1+0010::@6@secret'").expect("valid wire");
    let error = segments[1]
        .decode_as::<Hirms2>()
        .expect_err("feedback text cannot be binary");
    assert!(matches!(error, DecodeError::Payload(_)));
    assert!(!format!("{error:?}").contains("secret"));
    assert!(parse_message(b"HIRMS:2:99+unterminated").is_err());
}
