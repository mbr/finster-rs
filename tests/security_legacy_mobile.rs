//! Independent wire examples for the archived PIN/TAN E.2.3 layouts.

mod schema_support;

use finster::{
    field::security::legacy_mobile::{Action, Target},
    segments::{
        SegmentPayload,
        hi::{Himtas1, Himtfs2, Himtrs1, Himtrs2},
        hk::{Hkmta2, Hkmtf1, Hkmtf2, Hkmtr1, Hkmtr2, Hkmts1, Hkmts2, Hktml1},
    },
    wire::writer::MessageWriter,
};
use schema_support::{decode, encoded};

/// Checks that a syntactically valid segment is rejected by its typed decoder.
fn reject<T: SegmentPayload>(wire: &[u8]) {
    assert!(decode::<T>(wire).is_err());
}

/// Checks the archived account group, BPD flag counts and list target.
#[test]
fn archived_layouts() {
    let order = decode::<Hkmts1>(b"HKMTS:5:1+00123+name+::000123::280:12345678'")
        .expect("national account");
    order
        .options
        .check_requirements(true)
        .expect("account supplied");
    let original = decode::<Himtrs1>(b"HIMTRS:5:1:2+3+1+2+J'").expect("one flag");
    let revised = decode::<Himtrs2>(b"HIMTRS:5:2:2+3+1+2+N:J'").expect("two flags");
    assert!(original.debit_account_required);
    assert!(!revised.debit_account_required && revised.consent_supported);
    let list = Hktml1 {
        target: Target::List(sec::Secret::new("001".into())),
        action: Action::Deactivate,
    };
    assert_eq!(
        encoded(&list, 5, None).expect("list target"),
        b"HKTML:5:1+L+001++D'"
    );
}

/// Checks negotiated requirements and redaction of connection details.
#[test]
fn connection_values() {
    let order = decode::<Hkmts2>(
        b"HKMTS:1:2+(0170) 1234567+priv\xe9?+name+DE00000000000000000000:TESTDE00XXX+N'",
    )
    .expect("registration with account and consent");
    let debug = format!("{order:?}");
    for sensitive in ["0170", "priv", "DE000", "TESTDE"] {
        assert!(!debug.contains(sensitive));
    }
    order
        .options
        .check_requirements(true, true)
        .expect("both supplied");
    let change = decode::<Hkmta2>(b"HKMTA:1:2++old+new'").expect("change without options");
    for (account, contact) in [(true, false), (false, true)] {
        assert!(change.options.check_requirements(account, contact).is_err());
    }
}

/// Checks malformed shapes, code domains, conditional fields and version leaks.
#[test]
fn rejects_malformed_segments() {
    reject::<Hkmtr1>(b"HKMTR:1:1:2+123+name'");
    reject::<Hkmtr1>(b"HKMTR:1:1+abc+name'");
    reject::<Hkmtr1>(b"HKMTR:1:1++name'");
    reject::<Hkmtr2>(b"HKMTR:1:2+1+name+IBAN'");
    reject::<Hkmtr1>(b"HKMTR:1:1+123+name++J'");
    reject::<Hkmta2>(b"HKMTA:1:2++old+new++Y'");
    reject::<Hkmta2>(b"HKMTA:1:2+@0@+old+new'");
    reject::<Hkmtf2>(b"HKMTF:1:2+name+@1@1'");
    reject::<Hkmtf1>(b"HKMTF:1:1+name:x+1'");
    reject::<Hktml1>(b"HKTML:1:1+G++name+L'");
    reject::<Hktml1>(b"HKTML:1:1+L+++L'");
    reject::<Hktml1>(b"HKTML:1:1+M+123+name+D'");
    reject::<Hktml1>(b"HKTML:1:1+G+++X'");
    reject::<Hktml1>(b"HKTML:1:1+B+++L'");
    reject::<Himtrs2>(b"HIMTRS:1:2:1+1+1+1+J'");
    reject::<Himtas1>(b"HIMTAS:1:1:1+1+1+1+J:N'");
    reject::<Himtrs1>(b"HIMTRS:1:1:1+1+1+1+@1@J'");
    reject::<Himtfs2>(b"HIMTFS:1:2:1+1+1+1+N'");
    reject::<Himtfs2>(b"HIMTFS:1:2:+1+1+1'");
}

/// Checks inclusive limits on unescaped wire octets for secret fields.
fn limit<T: SegmentPayload>(prefix: &[u8], octet: u8, count: usize, suffix: &[u8]) {
    let mut bytes = prefix.to_vec();
    bytes.resize(bytes.len() + count, octet);
    let end = bytes.len();
    bytes.extend_from_slice(suffix);
    decode::<T>(&bytes).expect("inclusive field limit");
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
    let order = decode::<Hkmtf2>(b"HKMTF:1:2+name+secret-code'").expect("long v2 code");
    assert!(!format!("{order:?}").contains("secret-code"));
    let short = Hkmtf1 {
        name: order.name,
        code: order.code,
    };
    let mut output = b"prefix".to_vec();
    assert!(
        MessageWriter::new(&mut output)
            .write_payload(1, None, &short)
            .is_err()
    );
    assert_eq!(output, b"prefix");
}
