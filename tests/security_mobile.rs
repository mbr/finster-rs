//! Independent wire fixtures for Security PIN/TAN C.3.4.

use finster::{
    parse_message,
    security::mobile::{
        self, Mobile,
        order::{Class, Order},
        parameters::Requirements,
    },
    wire::writer::MessageWriter,
};

/// Decodes exactly one fixture and compares its encoding to the original bytes.
fn fixture(bytes: &[u8]) -> Mobile {
    let segments = parse_message(bytes).expect("valid wire");
    let [segment] = segments.as_slice() else {
        panic!("expected one segment")
    };
    let parsed = mobile::decode(segment).expect("valid mobile schema");
    let mut out = Vec::new();
    parsed
        .write(&mut MessageWriter::new(&mut out), segment.seg_num())
        .expect("encodable");
    assert_eq!(out, bytes);
    parsed
}

/// Verifies rejection above the wire grammar level.
fn rejected(bytes: &[u8]) {
    let s = parse_message(bytes).expect("valid wire");
    assert!(mobile::decode(&s[0]).is_err());
}

/// Verifies handling of phone notation, consent position, aliases and Latin-1.
#[test]
fn connection_orders() {
    for bytes in [
        b"HKMTR:1:3+M+0170/1234567+phone'".as_slice(),
        b"HKMTS:1:3+B++wallet++N'",
        b"HKMTB:1:3+B++old+new'",
        b"HKMTF:1:3+B+t\xe9l?+1+placeholder?:123'",
    ] {
        let order = fixture(bytes);
        assert!(!format!("{order:?}").contains("placeholder"));
    }
    let Mobile::Order(Order::Change {
        connection,
        old,
        alternate: false,
    }) = fixture(b"HKMTA:2:3+M+(0170) 1234567+before+after+DE00000000000000000000:TESTDE00XXX+J'")
    else {
        panic!("expected change")
    };
    assert_eq!(old.reveal(), "before");
    assert_eq!(connection.name.reveal(), "after");
    assert_eq!(connection.contact, Some(true));
    connection
        .check_requirements(Requirements {
            debit_account_required: true,
            contact_consent_supported: true,
        })
        .expect("requirements met");
    let Mobile::Order(Order::Register { connection, .. }) = fixture(b"HKMTR:1:3+B++name'") else {
        panic!("expected registration")
    };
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
        fixture(bytes);
    }
    for bytes in [
        b"HKTML:1:2+L+++L'".as_slice(),
        b"HKTML:1:2+G+001++D'",
        b"HKTML:1:2+S++name+D'",
        b"HKTML:1:2+B+++D'",
        b"HKTML:1:2+M+1+name+D'",
        b"HKTML:1:2+A+++X'",
    ] {
        rejected(bytes);
    }
}

/// Rejects invalid types, versions, arities and oversized or missing payloads.
#[test]
fn malformed_orders() {
    for bytes in [
        b"HKMTF:1:3+M+n+@1@1'".as_slice(),
        b"HKMTF:1:3+M+n:extra+code'",
        b"HKMTF:1:3+L+n+code'",
        b"HKMTF:1:2+M+n+code'",
        b"HKMTR:1:3+M++n'",
        b"HKMTA:1:3+B+@0@+old+new'",
        b"HKMTR:1:3+M+01abc+name'",
        b"HKMTR:1:3+M+0+name++X'",
        b"HKMTR:1:3+M+0+name++N+extra'",
        b"HKMTA:1:3+M+0++name'",
        b"HKMTA:1:3+M+0+old+new+DE00'",
        b"HKMTR:1:3+B++name+@0@'",
    ] {
        rejected(bytes);
    }
    rejected(format!("HKMTR:1:3+M+{}+name'", "0".repeat(36)).as_bytes());
    rejected(format!("HKMTF:1:3+B+{}+code'", "n".repeat(33)).as_bytes());
    rejected(format!("HKMTF:1:3+B+n+{}'", "c".repeat(65)).as_bytes());
}

/// Checks outbound length validation and redaction without relying on decoding.
#[test]
fn invalid_activation_does_not_append_or_disclose() {
    let order = Mobile::Order(Order::Activate {
        class: Class::Mobile,
        name: sec::Secret::new("hidden-name".into()),
        code: sec::Secret::new("sensitive".repeat(8)),
    });
    let mut out = b"prefix".to_vec();
    let err = order
        .write(&mut MessageWriter::new(&mut out), 1)
        .expect_err("oversized activation code");
    assert_eq!(out, b"prefix");
    let diagnostic = format!("{order:?} {err:?}");
    assert!(!diagnostic.contains("sensitive") && !diagnostic.contains("hidden-name"));
}

/// Requires a reference for every bank layout and forbids it for every order ID.
#[test]
fn reference_direction() {
    for bytes in [
        b"HIMTRS:2:3+1+1+1+J:N'".as_slice(),
        b"HIMTAS:2:3+1+1+1+N:J'",
        b"HIMTFS:2:3+1+1+1'",
        b"HITMLS:2:2+1+1+1'",
        b"HKMTR:1:3:1+M+0170+name'",
        b"HKMTS:1:3:1+B++name'",
        b"HKMTF:1:3:1+M+n+code'",
        b"HKMTA:1:3:1+M+0170+old+new'",
        b"HKMTB:1:3:1+B++old+new'",
        b"HKTML:1:2:1+A+++D'",
    ] {
        rejected(bytes);
    }
}

/// Invalid reference numbers must not leave a partial bank segment in the buffer.
#[test]
fn invalid_parameter_reference_does_not_append() {
    let Mobile::Parameters(parameters) = fixture(b"HIMTFS:4:3:2+1+1+1'") else {
        panic!("expected parameters")
    };
    assert_eq!(parameters.reference, 2);
    for invalid in [0, 1000] {
        let mut p = parameters;
        p.reference = invalid;
        let mut out = b"prefix".to_vec();
        assert!(
            Mobile::Parameters(p)
                .write(&mut MessageWriter::new(&mut out), 4)
                .is_err()
        );
        assert_eq!(out, b"prefix");
    }
}

/// Checks all four BPD layouts, including the two mandatory registration flags.
#[test]
fn parameter_layouts() {
    for bytes in [
        b"HIMTRS:2:3:1+999+3+4+J:N'".as_slice(),
        b"HIMTAS:2:3:2+1+0+0+N:J'",
        b"HIMTFS:2:3:3+0+1+2'",
        b"HITMLS:2:2:999+5+0+4'",
    ] {
        fixture(bytes);
    }
    for bytes in [
        b"HIMTRS:2:3:1+1+1+1+J'".as_slice(),
        b"HIMTAS:2:3:1+1+1+1+J:X'",
        b"HIMTFS:2:3:1+1+1+1+N:J'",
        b"HITMLS:2:2:1+01+0+0'",
        b"HIMTFS:2:3:1+1+4+0'",
        b"HITMLS:2:2:1+1+1+5'",
        b"HIMTRS:2:2:1+1+1+1+J:N'",
        b"HIMTBS:2:3:1+1+1+1+J:N'",
    ] {
        rejected(bytes);
    }
}
