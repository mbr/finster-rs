//! Independent wire examples for the archived PIN/TAN E.2.3 layouts.

use finster::{
    parse_message,
    security::{
        SecurityError,
        legacy_mobile::{
            Himtas1, Himtas2, Himtfs1, Himtfs2, Himtrs1, Himtrs2, Hitmls1, Hkmta1, Hkmta2, Hkmtb1,
            Hkmtb2, Hkmtf1, Hkmtf2, Hkmtr1, Hkmtr2, Hkmts1, Hkmts2, Hktml1,
        },
    },
    segments::{Segment, SegmentPayload, SerdeSegmentPayload},
    serde::ser::to_body,
    wire::writer::MessageWriter,
};

/// Decodes a single hand-built segment and checks its exact serialization.
fn fixture<T>(bytes: &[u8]) -> T
where
    T: SegmentPayload<DecodeError = SecurityError>
        + SerdeSegmentPayload
        + serde::Serialize
        + PartialEq,
{
    let segments = parse_message(bytes).expect("valid wire");
    let [s] = segments.as_slice() else {
        panic!("single segment expected")
    };
    let value = s.decode_as::<T>().expect("archived mobile segment");
    let mut out = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut out);
        let mut seg = match s.reference() {
            Some(r) => writer.segment_with_reference(T::TYPE, s.seg_num(), T::VERSION, r),
            None => writer.segment(T::TYPE, s.seg_num(), T::VERSION),
        }
        .expect("valid header");
        value.write(&mut seg).expect("valid schema");
    }
    assert!(out == bytes, "legacy body mismatch");
    let start = bytes.iter().position(|&b| b == b'+').expect("body fields");
    let body = &bytes[start..];
    let encoded = to_body(&value).expect("Serde encode");
    assert!(encoded == out[start..out.len() - 1], "Serde body mismatch");
    let wire = [&out[..start], &encoded, b"'"].concat();
    let parsed = parse_message(&wire).expect("Serde output syntax");
    assert!(
        parsed[0]
            .decode_as::<T>()
            .expect("legacy decodes Serde output")
            == value
    );
    let legacy = parse_message(&out).expect("legacy output syntax");
    assert!(
        legacy[0]
            .decode_serde_as::<T>()
            .expect("Serde decodes legacy output")
            == value
    );
    let reference = if s.reference().is_some() { ":2" } else { "" };
    let wrong_ref = if reference.is_empty() { ":2" } else { "" };
    for header in [
        format!("{}:5:{}{wrong_ref}", T::TYPE, T::VERSION),
        format!("XXXXX:5:{}{reference}", T::VERSION),
        format!("{}:5:9{reference}", T::TYPE),
    ] {
        reject::<T>(&[header.as_bytes(), body].concat());
    }
    value
}

/// Checks that a syntactically valid segment is rejected by its typed decoder.
fn reject<T: SerdeSegmentPayload>(wire: &[u8]) {
    let segments = parse_message(wire).expect("valid wire syntax");
    assert!(
        segments[0].decode_as::<T>().is_err(),
        "legacy accepted invalid segment"
    );
    assert!(
        segments[0].decode_serde_as::<T>().is_err(),
        "Serde accepted invalid segment"
    );
}

/// Covers each archived identifier/version pair and alternative order spelling.
#[test]
fn archived_layouts() {
    fixture::<Hkmtr1>(b"HKMTR:5:1+00123+test'");
    fixture::<Hkmtr2>(b"HKMTR:5:2+0170/123+test++N'");
    fixture::<Hkmts1>(b"HKMTS:5:1+00123+name+::000123::280:12345678'");
    fixture::<Hkmts2>(b"HKMTS:5:2+00123+name'");
    fixture::<Hkmtf1>(b"HKMTF:5:1+medium+12345678'");
    fixture::<Hkmtf2>(b"HKMTF:5:2+medium+123456789'");
    fixture::<Hkmta1>(b"HKMTA:5:1++old+new'");
    fixture::<Hkmta2>(b"HKMTA:5:2++old+new++J'");
    fixture::<Hkmtb1>(b"HKMTB:5:1+123+old+new'");
    fixture::<Hkmtb2>(b"HKMTB:5:2+123+old+new'");
    fixture::<Hktml1>(b"HKTML:5:1+L+001++D'");
    fixture::<Hktml1>(b"HKTML:5:1+G+++L'");
    fixture::<Hktml1>(b"HKTML:5:1+M++medium+D'");
    fixture::<Himtrs1>(b"HIMTRS:5:1:2+3+1+2+J'");
    fixture::<Himtrs2>(b"HIMTRS:5:2:2+3+1+2+N:J'");
    fixture::<Himtas1>(b"HIMTAS:5:1:3+3+1+2+N'");
    fixture::<Himtas2>(b"HIMTAS:5:2:4+3+1+2+J:N'");
    fixture::<Himtfs1>(b"HIMTFS:5:1:1+3+1+2'");
    fixture::<Himtfs2>(b"HIMTFS:5:2:2+3+1+2'");
    fixture::<Hitmls1>(b"HITMLS:5:1:4+3+1+2'");
}

/// Checks positional semantics, FinTS escaping, and secret redaction.
#[test]
fn connection_values() {
    let order = fixture::<Hkmts2>(
        b"HKMTS:1:2+(0170) 1234567+priv\xe9?+name+DE00000000000000000000:TESTDE00XXX+N'",
    );
    let debug = format!("{order:?}");
    for sensitive in ["0170", "priv", "DE000", "TESTDE"] {
        assert!(!debug.contains(sensitive));
    }
    assert_eq!(order.name.reveal(), "priv\u{e9}+name");
    assert_eq!(order.options.consent, Some(false));
    order
        .options
        .check_requirements(true, true)
        .expect("both supplied");
    let change = fixture::<Hkmta2>(b"HKMTA:1:2++old+new'");
    for (account, contact) in [(true, false), (false, true)] {
        assert!(change.options.check_requirements(account, contact).is_err());
    }
    assert!(
        !format!("{:?}", fixture::<Hkmtf2>(b"HKMTF:1:2+name+secret-code'")).contains("secret-code")
    );
}

/// Checks malformed shapes, code domains, conditional fields and version leaks.
#[test]
fn rejects_malformed_segments() {
    reject::<Hkmtr1>(b"HKMTR:1:1+abc+name'");
    reject::<Hkmtr1>(b"HKMTR:1:1++name'");
    reject::<Hkmtr2>(b"HKMTR:1:2+1+name+IBAN'");
    reject::<Hkmtr1>(b"HKMTR:1:1+123+name++J'");
    reject::<Hkmta2>(b"HKMTA:1:2++old+new++Y'");
    reject::<Hkmta2>(b"HKMTA:1:2+@0@+old+new'");
    reject::<Hkmtf1>(b"HKMTF:1:1+name+123456789'");
    reject::<Hkmtf2>(b"HKMTF:1:2+name+@1@1'");
    reject::<Hkmtf1>(b"HKMTF:1:1+name:x+1'");
    reject::<Hktml1>(b"HKTML:1:1+G++name+L'");
    reject::<Hktml1>(b"HKTML:1:1+L+++L'");
    reject::<Hktml1>(b"HKTML:1:1+M+123+name+D'");
    reject::<Hktml1>(b"HKTML:1:1+G+++X'");
    reject::<Hktml1>(b"HKTML:1:1+B+++L'");
    reject::<Himtfs1>(b"HIMTFS:1:1:1+1+4+1'");
    reject::<Himtrs2>(b"HIMTRS:1:2:1+1+1+1+J'");
    reject::<Himtas1>(b"HIMTAS:1:1:1+1+1+1+J:N'");
    reject::<Himtrs1>(b"HIMTRS:1:1:1+1+1+1+@1@J'");
    reject::<Himtfs2>(b"HIMTFS:1:2:1+1+1+1+N'");
    reject::<Himtfs2>(b"HIMTFS:1:2:+1+1+1'");
}

/// Checks inclusive limits on unescaped wire octets for secret fields.
fn limit<
    T: SegmentPayload<DecodeError = SecurityError>
        + SerdeSegmentPayload
        + serde::Serialize
        + PartialEq,
>(
    prefix: &[u8],
    octet: u8,
    count: usize,
    suffix: &[u8],
) {
    let mut bytes = prefix.to_vec();
    bytes.resize(bytes.len() + count, octet);
    let end = bytes.len();
    bytes.extend_from_slice(suffix);
    fixture::<T>(&bytes);
    bytes.insert(end, octet);
    reject::<T>(&bytes);
}

/// Checks version-specific and shared length constraints.
#[test]
fn field_limits() {
    limit::<Hkmtr1>(b"HKMTR:1:1+", b'1', 35, b"+name'");
    limit::<Hkmtf1>(b"HKMTF:1:1+", 0xe9, 32, b"+code'");
    limit::<Hkmtf1>(b"HKMTF:1:1+name+", b'1', 8, b"'");
    limit::<Hkmtf2>(b"HKMTF:1:2+name+", b'1', 64, b"'");
    limit::<Hktml1>(b"HKTML:1:1+L+", b'1', 20, b"++L'");
}

/// Late write failures must leave earlier segments intact.
#[test]
fn writer_rejects_long_activation_code_atomically() {
    let order = fixture::<Hkmtf2>(b"HKMTF:1:2+name+123456789'");
    let short = Hkmtf1 {
        name: order.name,
        code: order.code,
    };
    assert!(to_body(&short).is_err());
    let mut output = b"prefix".to_vec();
    assert!(
        Segment::new(1, short)
            .write_to(&mut MessageWriter::new(&mut output))
            .is_err()
    );
    assert_eq!(output, b"prefix");
}
