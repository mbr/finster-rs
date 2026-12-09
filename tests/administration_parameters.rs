//! Wire-level examples and schema boundaries for Formals D.2 and E.2-3.

use finster::{
    field::administration::{
        NumberedPayload,
        parameters::{LimitKind, UnlistedTransactions},
    },
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hibpa3, Hiupa4, Hiupd6},
    },
    wire::writer::MessageWriter,
};

/// Decodes a single parameter segment from a wire fixture.
fn decode<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError> {
    parse_message(wire).expect("valid framing")[0].decode_as()
}

/// Distinguishes field mappings that a symmetric codec could swap unnoticed.
#[test]
fn bank_capabilities_and_user_policy() {
    let bank = decode::<Hibpa3>(b"HIBPA:4:3:3+3+280:10020030+Bank+1+1:2+210:300++60+180'")
        .expect("bank parameters");
    assert_eq!(bank.versions, [210, 300]);
    assert_eq!(bank.min_timeout, Some(60));
    let user = decode::<Hiupa4>(b"HIUPA:4:4:3+0001+0+1++bilateral'").expect("user parameters");
    assert_eq!(user.unlisted, UnlistedTransactions::CheckOnline);
    assert_eq!(user.extension.as_deref(), Some("bilateral"));
}

/// Reads the period and amount at their respective offsets within permissions.
#[test]
fn permission_limits() {
    let account =
        decode::<Hiupd6>(b"HIUPD:1:6:1+++id+++Holder++++HKKAZ:1:Z:::14+HKCCS:2:T:1200,5:EUR'")
            .expect("account permissions");
    let rolling = account.permissions[0]
        .limit
        .as_ref()
        .expect("rolling limit");
    assert_eq!((rolling.kind, rolling.days), (LimitKind::Rolling, Some(14)));
    let daily = account.permissions[1].limit.as_ref().expect("daily limit");
    assert_eq!(
        daily.amount.as_ref().expect("amount").value,
        "1200,5".parse().expect("value")
    );
}

/// E.3 permits a legacy 35-character IBAN on input, not on output.
#[test]
fn legacy_iban_is_shortened_on_decode() {
    let iban = "1".repeat(34);
    let wire = format!("HIUPD:1:6:1++{iban}2+abc+++Meier'");
    let account = decode::<Hiupd6>(wire.as_bytes()).expect("legacy IBAN");
    assert_eq!(account.iban.as_ref().expect("IBAN").as_str(), iban);
    let mut bytes = Vec::new();
    account
        .encode(&mut MessageWriter::new(&mut bytes), 1, Some(1))
        .expect("encode");
    assert_eq!(
        bytes,
        format!("HIUPD:1:6:1++{iban}+abc+++Meier'").as_bytes()
    );
}

/// H.1.2 reserves all 999 transaction slots before the account extension.
#[test]
fn account_extension_after_transaction_slots() {
    let bare = b"HIUPD:4:6:3+++customer+++Holder++++HKSAL:1'";
    let mut wire = bare[..bare.len() - 1].to_vec();
    wire.extend(std::iter::repeat_n(b'+', 999));
    wire.extend_from_slice(b"extension'");
    let parsed = decode::<Hiupd6>(&wire).expect("padded permission list");
    assert_eq!(parsed.permissions.len(), 1);
    assert_eq!(parsed.extension.as_deref(), Some("extension"));

    let mut account = decode::<Hiupd6>(bare).expect("unpadded permission list");
    account.extension = Some("extension".into());
    let mut bytes = Vec::new();
    account
        .encode(&mut MessageWriter::new(&mut bytes), 4, Some(3))
        .expect("encode");
    assert_eq!(bytes, wire);
}

/// Checks parameter-specific codes, limits and transaction-slot constraints.
#[test]
fn rejects_invalid_parameter_fields() {
    for lists in ["+300", "4+300", "1+300:030"] {
        let wire = format!("HIBPA:1:3:1+3+280:10020030+Bank+1+{lists}'");
        assert!(
            decode::<Hibpa3>(wire.as_bytes()).is_err(),
            "accepted {lists}"
        );
    }
    assert!(decode::<Hiupa4>(b"HIUPA:1:4:1+abc+2+3'").is_err());
    assert!(decode::<Hiupd6>(b"HIUPD:1:6:1+++id+0++Holder'").is_err());
    for tail in [
        "+HKSAL:4",
        "X",
        "Z:2,:EUR",
        "T:2,",
        "T:2,:EUR+HKSAL:1:E",
        "+HKSAL:1+extension",
        "+HKSAL:1++HKCCS:0",
        "+HKSAL:@1@1",
    ] {
        let wire = format!("HIUPD:1:6:1+++id+++Holder+++{tail}'");
        assert!(
            decode::<Hiupd6>(wire.as_bytes()).is_err(),
            "accepted {tail}"
        );
    }
}

/// Invalid usage diagnostics must not disclose the customer's field values.
#[test]
fn invalid_user_parameter_is_redacted() {
    let err = decode::<Hiupa4>(b"HIUPA:1:4:1+customer-marker+2+invalid-marker'")
        .expect_err("invalid UPD usage");
    for diagnostic in [err.to_string(), format!("{err:?}")] {
        assert!(!diagnostic.contains("marker"));
    }
}

/// Both missing references and invalid user parameters leave prior output intact.
#[test]
fn outbound_errors_preserve_prior_segments() {
    let mut user = decode::<Hiupa4>(b"HIUPA:1:4:1+abc+1+0'").expect("valid UPD");
    let mut bytes = b"prefix".to_vec();
    assert!(
        user.encode(&mut MessageWriter::new(&mut bytes), 1, None)
            .is_err()
    );
    user.name = Some("a".repeat(36));
    assert!(
        user.encode(&mut MessageWriter::new(&mut bytes), 1, Some(1))
            .is_err()
    );
    assert_eq!(bytes, b"prefix");
}
