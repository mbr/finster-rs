//! Independent wire examples for the two-step TAN layouts in PIN/TAN B.5.

use finster::{
    field::security::tan::{OrderDetails, Process},
    parse_message,
    segments::{
        DecodeError, Segment, SegmentPayload,
        hi::{Hitan6, Hitan7},
        hk::{Hktan6, Hktan7},
    },
    wire::writer::MessageWriter,
};
use sec::Secret;

/// Decodes a lexically valid TAN fixture.
fn decode<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError> {
    parse_message(wire).expect("lexically valid fixture")[0].decode_as::<T>()
}

/// A hash order can specify distinct ordering and SMS charge accounts.
#[test]
fn hash_order_separates_the_ordering_and_sms_accounts() {
    let wire = b"HKTAN:4:6+1+HKCCS+IBAN:BIC+@3@+\x00'++N++::123::280:10020030+7+P?:1::P3+Ger\xe4t'";
    let order = decode::<Hktan6>(wire).expect("hash order");
    let ordering = order.details.account.expect("ordering account");
    let sms = order.details.sms_account.expect("SMS charge account");
    assert!(ordering.iban.expect("international account").reveal() == "IBAN");
    assert!(sms.account.expect("domestic account").reveal() == "123");
}

/// Status polling is available only in version 7, in both directions.
#[test]
fn status_requires_version_seven() {
    assert!(matches!(
        decode::<Hktan6>(b"HKTAN:1:6+S++++r+N'"),
        Err(DecodeError::Payload(_))
    ));
    assert_eq!(
        decode::<Hktan7>(b"HKTAN:1:7+S++++r+N'")
            .expect("poll")
            .process,
        Process::Status
    );
    assert!(matches!(
        decode::<Hitan6>(b"HITAN:2:6:1+S++r'"),
        Err(DecodeError::Payload(_))
    ));
    assert_eq!(
        decode::<Hitan7>(b"HITAN:2:7:1+S++r'")
            .expect("status")
            .process,
        Process::Status
    );
}

/// Rejects invalid process dependencies and TAN-specific group shapes.
#[test]
fn rejects_malformed_payloads() {
    for wire in [
        b"HKTAN:1:7+9'".as_slice(),
        b"HKTAN:1:7+1+++++N'",
        b"HKTAN:1:7+4+hkidn'",
        b"HKTAN:1:7+2+++++N'",
        b"HKTAN:1:7+2++++r'",
        b"HKTAN:1:7+4+++++N'",
        b"HKTAN:1:7+4++++++J'",
        b"HKTAN:1:7+1+HKCCS+IBAN+++N'",
        b"HKTAN:1:7+1+HKCCS+::A+++N'",
        b"HKTAN:1:7+1+HKCCS+::A::XX+++N'",
        b"HKTAN:1:7+1+HKCCS+++r+N++++p'",
        b"HKTAN:1:7+1+HKCCS++++N+++2+a:'",
        b"HKTAN:1:7+1+HKCCS++++N+++2+a:b:c:d:e:f:g:h:i:j'",
        b"HKTAN:1:7+1+HKCCS++++N+++01'",
        b"HKTAN:1:7+2++++r+N++++++1:@1@A:@1@B:@1@C:D'",
    ] {
        assert!(
            matches!(decode::<Hktan7>(wire), Err(DecodeError::Payload(_))),
            "{wire:?}"
        );
    }
    for wire in [
        b"HITAN:1:7:4+4++r'".as_slice(),
        b"HITAN:1:7:4+2+@2@xx+r'",
        b"HITAN:1:7:4+4++r+c++20230229:235959'",
        b"HITAN:1:7:4+4++r+c++20240229:235960'",
    ] {
        assert!(
            matches!(decode::<Hitan7>(wire), Err(DecodeError::Payload(_))),
            "{wire:?}"
        );
    }
}

/// Checks the inclusive challenge and hash length limits on original wire bytes.
#[test]
fn enforces_challenge_and_order_hash_limits() {
    for len in [2048, 2049] {
        let mut wire = b"HITAN:6:7:4+4++r+".to_vec();
        wire.resize(wire.len() + len, 0xfc);
        wire.push(b'\'');
        assert_eq!(decode::<Hitan7>(&wire).is_ok(), len == 2048);
    }
    for len in [256, 257] {
        let mut wire = format!("HKTAN:6:6+1+HKIDN++@{len}@").into_bytes();
        wire.resize(wire.len() + len, b'+');
        wire.extend_from_slice(b"++N'");
        assert_eq!(decode::<Hktan6>(&wire).is_ok(), len == 256);
    }
}

/// Keeps bank-provided data out of challenge diagnostics.
#[test]
fn challenge_debug_redacts_bank_data() {
    let challenge =
        decode::<Hitan7>(b"HITAN:6:7:4+4++secret?+ref+Pr\xfcfen<br>?: Wert+@4@\x00'+:+20240229:235959+secret reader'").expect("challenge");
    assert!(!format!("{challenge:?}").contains("secret"));
}

/// Checks rollback for late validation failures without logging rejected values.
#[test]
fn writer_failure_preserves_prefix_and_redacts_values() {
    let r = Hktan7 {
        process: Process::Submit,
        details: OrderDetails {
            order_reference: Some(Secret::new("private-reference".into())),
            further_tan: Some(false),
            medium: Some(Secret::new("private".repeat(5))),
            ..OrderDetails::default()
        },
    };
    let mut out = b"prefix".to_vec();
    let segment = Segment::new(3, r);
    let e = segment
        .write_to(&mut MessageWriter::new(&mut out))
        .expect_err("oversize medium");
    assert_eq!(out, b"prefix");
    assert!(!format!("{segment:?} {e:?} {e}").contains("private"));
}
