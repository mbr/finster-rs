//! Independent wire fixtures for Security PIN/TAN C.3.4.

use std::fmt::Debug;

use finster::{
    parse_message,
    security::{
        SecurityError,
        mobile::{
            Himtas3, Himtfs3, Himtrs3, Hitmls2, Hkmta3, Hkmtb3, Hkmtf3, Hkmtr3, Hkmts3, Hktml2,
            order::Class, parameters::Requirements,
        },
    },
    segments::{Segment, SegmentPayload},
    serde::ser::to_body,
    wire::writer::MessageWriter,
};
use serde::{Serialize, de::DeserializeOwned};

/// Crosses the codecs in both directions under the original fixture header.
fn fixture<T>(bytes: &[u8]) -> T
where
    T: Debug + DeserializeOwned + Eq + SegmentPayload<DecodeError = SecurityError> + Serialize,
{
    let segments = parse_message(bytes).expect("valid wire");
    let [s] = segments.as_slice() else {
        panic!("expected one segment")
    };
    let payload = s.decode_as::<T>().expect("valid mobile schema");
    let body = to_body(&payload).expect("Serde encode of legacy payload");
    let header_end = bytes.iter().position(|&b| b == b'+').expect("body");
    let derived = [&bytes[..header_end], &body, b"'"].concat();
    assert!(derived == bytes, "Serde body mismatch");
    let decoded = parse_message(&derived).expect("valid Serde wire")[0]
        .decode_as::<T>()
        .expect("legacy decode of Serde wire");
    assert_eq!(decoded, payload);
    let mut out = Vec::new();
    {
        let mut writer = MessageWriter::new(&mut out);
        let mut segment = if let Some(reference) = s.reference() {
            writer.segment_with_reference(T::TYPE, s.seg_num(), T::VERSION, reference)
        } else {
            writer.segment(T::TYPE, s.seg_num(), T::VERSION)
        }
        .expect("valid header");
        payload.write(&mut segment).expect("legacy encode");
    }
    assert!(out == bytes, "legacy body mismatch");
    let decoded = parse_message(&out).expect("valid legacy wire")[0]
        .decode_serde_as::<T>()
        .expect("Serde decode of legacy wire");
    assert_eq!(decoded, payload);
    payload
}

/// Verifies rejection above the wire grammar level.
fn rejected<T: DeserializeOwned + SegmentPayload>(bytes: &[u8]) {
    let s = parse_message(bytes).expect("valid wire");
    assert!(s[0].decode_as::<T>().is_err());
    assert!(s[0].decode_serde_as::<T>().is_err());
}

/// Verifies handling of phone notation, consent position, aliases and Latin-1.
#[test]
fn connection_orders() {
    fixture::<Hkmtr3>(b"HKMTR:1:3+M+0170/1234567+phone'");
    fixture::<Hkmts3>(b"HKMTS:1:3+B++wallet++N'");
    fixture::<Hkmts3>(b"HKMTS:1:3+B++wallet+::123::280:12345678'");
    fixture::<Hkmtb3>(b"HKMTB:1:3+B++old+new'");
    let activation = fixture::<Hkmtf3>(b"HKMTF:1:3+B+t\xe9l?+1+placeholder?:123'");
    assert!(!format!("{activation:?}").contains("placeholder"));
    let Hkmta3 { connection, old } = fixture::<Hkmta3>(
        b"HKMTA:2:3+M+(0170) 1234567+before+after+DE00000000000000000000:TESTDE00XXX+J'",
    );
    assert_eq!(old.reveal(), "before");
    assert_eq!(connection.name.reveal(), "after");
    assert_eq!(connection.contact, Some(true));
    connection
        .check_requirements(Requirements {
            debit_account_required: true,
            contact_consent_supported: true,
        })
        .expect("requirements met");
    let connection = fixture::<Hkmtr3>(b"HKMTR:1:3+B++name'").connection;
    for requirements in [
        Requirements {
            debit_account_required: true,
            contact_consent_supported: false,
        },
        Requirements {
            debit_account_required: false,
            contact_consent_supported: true,
        },
    ] {
        assert!(connection.check_requirements(requirements).is_err());
    }
}

/// Checks all target layouts and the class-dependent forbidden positions.
#[test]
fn removal_targets() {
    for bytes in [
        b"HKTML:1:2+A+++D'".as_slice(),
        b"HKTML:1:2+L+00001++L'",
        b"HKTML:1:2+G+++L'",
        b"HKTML:1:2+M++mobile+D'",
        b"HKTML:1:2+S+++D'",
        b"HKTML:1:2+B++wallet+L'",
    ] {
        fixture::<Hktml2>(bytes);
    }
    for bytes in [
        b"HKTML:1:2+L+++L'".as_slice(),
        b"HKTML:1:2+G+001++D'",
        b"HKTML:1:2+S++name+D'",
        b"HKTML:1:2+B+++D'",
        b"HKTML:1:2+M+1+name+D'",
        b"HKTML:1:2+A+++X'",
    ] {
        rejected::<Hktml2>(bytes);
    }
}

/// Rejects invalid identities, arities and oversized or missing payloads.
#[test]
fn malformed_orders() {
    for bytes in [
        b"HKMTF:1:3+M+n+@1@1'".as_slice(),
        b"HKMTF:1:3+M+n:extra+code'",
        b"HKMTF:1:3+L+n+code'",
        b"HKMTF:1:2+M+n+code'",
    ] {
        rejected::<Hkmtf3>(bytes);
    }
    for bytes in [
        b"HKMTR:1:3+M++n'".as_slice(),
        b"HKMTR:1:3+M+01abc+name'",
        b"HKMTR:1:3+M+0+name++X'",
        b"HKMTR:1:3+M+0+name++N+extra'",
        b"HKMTR:1:3+B++name+@0@'",
        b"HKMTR:1:3+B++name+::123::@3@280'",
        b"HKMTR:1:3+B++ name'",
        b"HKMTR:1:3+B++name++@1@J'",
        b"HKMTS:1:3+B++name'",
    ] {
        rejected::<Hkmtr3>(bytes);
    }
    for bytes in [
        b"HKMTA:1:3+B+@0@+old+new'".as_slice(),
        b"HKMTA:1:3+M+0++name'",
        b"HKMTA:1:3+M+0+old+new+DE00'",
    ] {
        rejected::<Hkmta3>(bytes);
    }
    rejected::<Hkmts3>(b"HKMTS:1:3+B++wallet++'");
    rejected::<Hkmtb3>(b"HKMTB:1:3+B++@1@1+new'");
    rejected::<Hkmtr3>(format!("HKMTR:1:3+M+{}+name'", "0".repeat(36)).as_bytes());
    rejected::<Hkmtf3>(format!("HKMTF:1:3+B+{}+code'", "n".repeat(33)).as_bytes());
    rejected::<Hkmtf3>(format!("HKMTF:1:3+B+n+{}'", "c".repeat(65)).as_bytes());
}

/// Checks outbound length validation and redaction without relying on decoding.
#[test]
fn invalid_activation_does_not_append_or_disclose() {
    let order = Segment::new(
        1,
        Hkmtf3 {
            class: Class::Mobile,
            name: sec::Secret::new("hidden-name".into()),
            code: sec::Secret::new("sensitive".repeat(8)),
        },
    );
    assert!(to_body(&order.inner).is_err());
    let mut out = b"prefix".to_vec();
    let err = order
        .write_to(&mut MessageWriter::new(&mut out))
        .expect_err("oversized activation code");
    assert_eq!(out, b"prefix");
    let diagnostic = format!("{order:?} {err:?}");
    assert!(!diagnostic.contains("sensitive") && !diagnostic.contains("hidden-name"));
}

/// Requires a reference for every bank layout and forbids it for every order ID.
#[test]
fn reference_direction() {
    rejected::<Himtrs3>(b"HIMTRS:2:3+1+1+1+J:N'");
    rejected::<Himtas3>(b"HIMTAS:2:3+1+1+1+N:J'");
    rejected::<Himtfs3>(b"HIMTFS:2:3+1+1+1'");
    rejected::<Hitmls2>(b"HITMLS:2:2+1+1+1'");
    rejected::<Hkmtr3>(b"HKMTR:1:3:1+M+0170+name'");
    rejected::<Hkmts3>(b"HKMTS:1:3:1+B++name'");
    rejected::<Hkmtf3>(b"HKMTF:1:3:1+M+n+code'");
    rejected::<Hkmta3>(b"HKMTA:1:3:1+M+0170+old+new'");
    rejected::<Hkmtb3>(b"HKMTB:1:3:1+B++old+new'");
    rejected::<Hktml2>(b"HKTML:1:2:1+A+++D'");
}

/// Checks all four BPD layouts, including the mandatory registration flags.
#[test]
fn parameter_layouts() {
    fixture::<Himtrs3>(b"HIMTRS:2:3:1+999+3+4+J:N'");
    fixture::<Himtas3>(b"HIMTAS:2:3:2+1+0+0+N:J'");
    fixture::<Himtfs3>(b"HIMTFS:2:3:3+0+1+2'");
    fixture::<Hitmls2>(b"HITMLS:2:2:999+5+0+4'");
    rejected::<Himtrs3>(b"HIMTRS:2:3:1+1+1+1+J'");
    rejected::<Himtas3>(b"HIMTAS:2:3:1+1+1+1+J:X'");
    rejected::<Himtas3>(b"HIMTAS:2:3:1+1+1+1+J:@1@N'");
    rejected::<Himtfs3>(b"HIMTFS:2:3:1+1+1+1+N:J'");
    rejected::<Hitmls2>(b"HITMLS:2:2:1+01+0+0'");
    rejected::<Himtfs3>(b"HIMTFS:2:3:1+1+4+0'");
    rejected::<Hitmls2>(b"HITMLS:2:2:1+1+1+5'");
    rejected::<Himtrs3>(b"HIMTRS:2:2:1+1+1+1+J:N'");
    rejected::<Himtas3>(b"HIMTBS:2:3:1+1+1+1+J:N'");
}
