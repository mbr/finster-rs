//! Independent wire fixtures for Security PIN/TAN C.3.4.

mod schema_support;

use finster::{
    field::security::mobile::{
        order::{Action, Class, Target},
        parameters::Requirements,
    },
    segments::{
        SegmentPayload,
        hi::{Himtas3, Himtfs3, Himtrs3},
        hk::{Hkmta3, Hkmtb3, Hkmtf3, Hkmtr3, Hkmts3, Hktml2},
    },
    wire::writer::MessageWriter,
};
use schema_support::{decode, encoded};

/// Verifies rejection above the wire grammar level.
fn rejected<T: SegmentPayload>(bytes: &[u8]) {
    assert!(decode::<T>(bytes).is_err());
}

/// Checks national phone notation and the negotiated account and consent rules.
#[test]
fn connection_orders() {
    decode::<Hkmtr3>(b"HKMTR:1:3+M+0170/1234567+phone'").expect("national phone");
    let Hkmtb3 { connection, old } = decode::<Hkmtb3>(
        b"HKMTB:2:3+M+(0170) 1234567+before+after+DE00000000000000000000:TESTDE00XXX+J'",
    )
    .expect("change with account and consent");
    assert_eq!(old.reveal(), "before");
    assert_eq!(connection.name.reveal(), "after");
    connection
        .check_requirements(Requirements {
            debit_account_required: true,
            contact_consent_supported: true,
        })
        .expect("requirements met");
    let connection = decode::<Hkmts3>(b"HKMTS:1:3+B++name'")
        .expect("bilateral registration")
        .connection;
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

/// Checks named target placement and the class-dependent forbidden positions.
#[test]
fn removal_targets() {
    let secoder = decode::<Hktml2>(b"HKTML:1:2+S+++D'").expect("Secoder without a name");
    assert_eq!(secoder.target, Target::Secoder);
    let remove = Hktml2 {
        target: Target::Named(Class::Bilateral, sec::Secret::new("wallet".into())),
        action: Action::Delete,
    };
    assert_eq!(
        encoded(&remove, 1, None).expect("named medium"),
        b"HKTML:1:2+B++wallet+L'"
    );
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
    let order = Hkmtf3 {
        class: Class::Mobile,
        name: sec::Secret::new("hidden-name".into()),
        code: sec::Secret::new("sensitive".repeat(8)),
    };
    let mut out = b"prefix".to_vec();
    let err = MessageWriter::new(&mut out)
        .write_payload(1, None, &order)
        .expect_err("oversized activation code");
    assert_eq!(out, b"prefix");
    let diagnostic = format!("{order:?} {err:?}");
    assert!(!diagnostic.contains("sensitive") && !diagnostic.contains("hidden-name"));
}

/// Distinguishes referenced bank parameters from unreferenced orders.
#[test]
fn reference_direction() {
    rejected::<Himtrs3>(b"HIMTRS:2:3+1+1+1+J:N'");
    rejected::<Hkmtr3>(b"HKMTR:1:3:1+M+0170+name'");
}

/// Checks BPD limits and the mandatory registration flags.
#[test]
fn parameter_layouts() {
    let params = decode::<Himtrs3>(b"HIMTRS:2:3:1+999+3+4+J:N'").expect("registration flags");
    assert!(
        params.requirements.debit_account_required
            && !params.requirements.contact_consent_supported
    );
    rejected::<Himtrs3>(b"HIMTRS:2:3:1+1+1+1+J'");
    rejected::<Himtas3>(b"HIMTAS:2:3:1+1+1+1+J:X'");
    rejected::<Himtas3>(b"HIMTAS:2:3:1+1+1+1+J:@1@N'");
    rejected::<Himtfs3>(b"HIMTFS:2:3:1+1+1+1+N:J'");
}
