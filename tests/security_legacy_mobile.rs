//! Independent wire examples for the archived PIN/TAN E.2.3 layouts.

use finster::{
    parse_message,
    security::legacy_mobile::{self, Body, Mobile, Requirements, Version},
    wire::writer::MessageWriter,
};

/// Decodes a single hand-built segment and checks its exact serialization.
fn fixture(bytes: &[u8]) -> Mobile {
    let segments = parse_message(bytes).expect("valid wire");
    let [s] = segments.as_slice() else {
        panic!("single segment expected")
    };
    let value = legacy_mobile::decode(s).expect("archived mobile segment");
    let mut out = Vec::new();
    value
        .write(&mut MessageWriter::new(&mut out), s.seg_num())
        .expect("valid schema");
    assert_eq!(out, bytes);
    value
}

/// Covers each archived identifier/version pair and alternative order spelling.
#[test]
fn archived_layouts() {
    for bytes in [
        b"HKMTR:5:1+00123+test'".as_slice(),
        b"HKMTR:5:2+0170/123+test++N'",
        b"HKMTS:5:1+00123+name+::000123::280:12345678'",
        b"HKMTS:5:2+00123+name'",
        b"HKMTF:5:1+medium+12345678'",
        b"HKMTF:5:2+medium+123456789'",
        b"HKMTA:5:1++old+new'",
        b"HKMTA:5:2++old+new++J'",
        b"HKMTB:5:1+123+old+new'",
        b"HKMTB:5:2+123+old+new'",
        b"HKTML:5:1+L+001++D'",
        b"HKTML:5:1+G+++L'",
        b"HKTML:5:1+M++medium+D'",
        b"HIMTRS:5:1:2+3+1+2+J'",
        b"HIMTRS:5:2:2+3+1+2+N:J'",
        b"HIMTAS:5:1:3+3+1+2+N'",
        b"HIMTAS:5:2:4+3+1+2+J:N'",
        b"HIMTFS:5:1:1+3+1+2'",
        b"HIMTFS:5:2:2+3+1+2'",
        b"HITMLS:5:1:4+3+1+2'",
    ] {
        fixture(bytes);
        let wire = std::str::from_utf8(bytes).expect("ASCII layout fixture");
        let (header, body) = wire.split_once('+').expect("segment body");
        if header.starts_with("HI") {
            let (prefix, _) = header.rsplit_once(':').expect("parameter reference");
            reject_reference(&format!("{prefix}+{body}"));
            reject_reference(&format!("{prefix}:+{body}"));
        } else {
            reject_reference(&format!("{header}:2+{body}"));
        }
    }
}

/// Checks a segment with a valid body but the wrong reference presence.
fn reject_reference(wire: &str) {
    let segments = parse_message(wire.as_bytes()).expect("valid header syntax");
    assert!(
        legacy_mobile::decode(&segments[0]).is_err(),
        "accepted {wire}"
    );
}

/// Checks positional semantics, FinTS escaping, and secret redaction.
#[test]
fn connection_values() {
    let order =
        fixture(b"HKMTS:1:2+(0170) 1234567+priv\xe9?+name+DE00000000000000000000:TESTDE00XXX+N'");
    let debug = format!("{order:?}");
    for sensitive in ["0170", "priv", "DE000", "TESTDE"] {
        assert!(!debug.contains(sensitive));
    }
    let Body::Register {
        alternate: true,
        name,
        options,
        ..
    } = order.body
    else {
        panic!("registration")
    };
    assert_eq!(name.reveal(), "priv\u{e9}+name");
    assert_eq!(options.consent, Some(false));
    options
        .check_requirements(Requirements {
            debit_account_required: true,
            consent_supported: Some(true),
        })
        .expect("both supplied");
    let Body::Change { options, .. } = fixture(b"HKMTA:1:2++old+new'").body else {
        panic!("change")
    };
    for (account, contact) in [(true, false), (false, true)] {
        assert!(
            options
                .check_requirements(Requirements {
                    debit_account_required: account,
                    consent_supported: Some(contact)
                })
                .is_err()
        );
    }
    assert!(!format!("{:?}", fixture(b"HKMTF:1:2+name+secret-code'")).contains("secret-code"));
}

/// Checks malformed shapes, code domains, conditional fields and version leaks.
#[test]
fn rejects_malformed_segments() {
    for bytes in [
        b"HKMTR:1:3+1+name'".as_slice(),
        b"HKMTR:1:1+abc+name'",
        b"HKMTR:1:1++name'",
        b"HKMTR:1:2+1+name+IBAN'",
        b"HKMTR:1:1+123+name++J'",
        b"HKMTA:1:2++old+new++Y'",
        b"HKMTA:1:2+@0@+old+new'",
        b"HKMTF:1:1+name+123456789'",
        b"HKMTF:1:2+name+@1@1'",
        b"HKMTF:1:1:1+name+1'",
        b"HKMTF:1:1+name:x+1'",
        b"HKTML:1:1+G++name+L'",
        b"HKTML:1:1+L+++L'",
        b"HKTML:1:1+M+123+name+D'",
        b"HKTML:1:1+G+++X'",
        b"HKTML:1:1+B+++L'",
        b"HKTML:1:2+G+++D'",
        b"HITMLS:1:2:1+1+1+1'",
        b"HIMTFS:1:1:1+1+4+1'",
        b"HIMTRS:1:2:1+1+1+1+J'",
        b"HIMTAS:1:1:1+1+1+1+J:N'",
        b"HIMTRS:1:1:1+1+1+1+@1@J'",
        b"HIMTFS:1:2:1+1+1+1+N'",
    ] {
        let s = parse_message(bytes).expect("valid syntax");
        assert!(legacy_mobile::decode(&s[0]).is_err(), "accepted {bytes:?}");
    }
}

/// Checks inclusive limits on unescaped wire octets for secret fields.
#[test]
fn field_limits() {
    for (prefix, octet, limit, suffix) in [
        ("HKMTR:1:1+", b'1', 35, "+name'"),
        ("HKMTF:1:1+", 0xe9, 32, "+code'"),
        ("HKMTF:1:1+name+", b'1', 8, "'"),
        ("HKMTF:1:2+name+", b'1', 64, "'"),
        ("HKTML:1:1+L+", b'1', 20, "++L'"),
    ] {
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.resize(bytes.len() + limit, octet);
        let end = bytes.len();
        bytes.extend_from_slice(suffix.as_bytes());
        fixture(&bytes);
        bytes.insert(end, octet);
        let segments = parse_message(&bytes).expect("valid syntax");
        assert!(legacy_mobile::decode(&segments[0]).is_err());
    }
}

/// Checks the common wire header rejects unrepresentable `HKVVB` references.
#[test]
fn writer_rejects_invalid_reference_numbers() {
    let mut value = fixture(b"HITMLS:5:1:4+3+1+2'");
    for invalid in [0, 1000] {
        let Body::Parameters { reference, .. } = &mut value.body else {
            panic!("expected parameters")
        };
        *reference = invalid;
        let mut output = Vec::new();
        assert!(
            value
                .write(&mut MessageWriter::new(&mut output), 5)
                .is_err()
        );
        assert!(output.is_empty());
    }
}

/// Late write failures must leave earlier segments intact.
#[test]
fn writer_rejects_version_mismatches_atomically() {
    for bytes in [
        b"HKMTF:1:2+name+123456789'".as_slice(),
        b"HKMTR:1:2+123+name++J'",
        b"HIMTAS:1:2:1+1+1+1+J:N'",
    ] {
        let mut order = fixture(bytes);
        order.version = Version::V1;
        let mut output = b"prefix".to_vec();
        assert!(
            order
                .write(&mut MessageWriter::new(&mut output), 1)
                .is_err()
        );
        assert_eq!(output, b"prefix");
    }
}
