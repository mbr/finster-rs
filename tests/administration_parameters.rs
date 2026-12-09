//! Wire-level examples and schema boundaries for Formals D.2 and E.2-3.

use finster::{
    administration::{
        NumberedPayload,
        parameters::{Hibpa3, Hiupa4, Hiupd6, LimitKind, UnlistedTransactions},
    },
    field::Amount,
    parse_message,
    segments::{DecodeError, SegmentPayload},
    wire::writer::MessageWriter,
};

/// Parses one complete segment using the binary-aware lexer.
fn decode<T: SegmentPayload>(wire: &[u8]) -> Result<T, DecodeError> {
    let segments = parse_message(wire).expect("valid wire syntax");
    assert_eq!(segments.len(), 1);
    segments[0].decode_as()
}

/// Checks that decoding recovers a body which writes the original bytes.
fn roundtrip<T: NumberedPayload>(wire: &[u8]) -> T {
    let body = decode::<T>(wire).expect("valid parameter body");
    let mut bytes = Vec::new();
    assert!(
        body.encode(&mut MessageWriter::new(&mut bytes), 4, None)
            .is_err()
    );
    MessageWriter::new(&mut bytes)
        .write_payload(4, Some(3), &body)
        .expect("encodable parameters");
    assert_eq!(bytes, wire);
    body
}

/// Exercises HIBPA's repeated elements, optional holes and Latin-1 text.
#[test]
fn bank_capabilities_and_timeout_positions() {
    let bank = roundtrip::<Hibpa3>(
        b"HIBPA:4:3:3+3+280:10020030+Bank ?+ S\xf6hne+1+1:2:3+201:210:220:300++60+180'",
    );
    assert_eq!(bank.name, "Bank + S\u{f6}hne");
    assert_eq!(bank.versions, [201, 210, 220, 300]);
    assert_eq!(bank.max_message_size, None);
    assert_eq!(bank.min_timeout, Some(60));
}

/// Distinguishes the usage code and preserves bilateral text as one DE.
#[test]
fn user_extension_without_display_name() {
    let user = roundtrip::<Hiupa4>(b"HIUPA:4:4:3+0001+0+1++x?:y??z'");
    assert_eq!(user.user_id, "0001");
    assert_eq!(user.unlisted, UnlistedTransactions::CheckOnline);
    assert_eq!(user.name, None);
    assert_eq!(user.extension.as_deref(), Some("x:y?z"));
}

/// Checks flattened account identification, limits and repeated permissions.
#[test]
fn account_fields_and_nested_amounts() {
    let a = roundtrip::<Hiupd6>(b"HIUPD:4:6:3+000123::280:10020030+DE123+abc+1+EUR+M\xfcller++Giro++HKSAL:0+HKKAZ:1:Z:::14+HKCCS:2:T:1200,5:EUR'");
    assert_eq!(a.account.expect("account").number, "000123");
    assert_eq!(a.permissions.len(), 3);
    assert_eq!(
        a.permissions[1].limit.as_ref().expect("rolling limit").kind,
        LimitKind::Rolling
    );
    assert_eq!(
        a.permissions[1].limit.as_ref().expect("rolling limit").days,
        Some(14)
    );
    assert_eq!(
        a.permissions[2]
            .limit
            .as_ref()
            .expect("amount limit")
            .amount,
        Some(Amount {
            value: "1200,5".parse().expect("value"),
            currency: "EUR".parse().expect("currency")
        })
    );
    roundtrip::<Hiupd6>(b"HIUPD:4:6:3+++abc+++Meier+++T:0,:EUR'");
}

/// E.3 permits a legacy 35-character IBAN on input, not on output.
#[test]
fn legacy_iban_is_shortened_on_decode() {
    let iban = "1".repeat(35);
    let wire = format!("HIUPD:1:6:1++{iban}+abc+++Meier'");
    let account = decode::<Hiupd6>(wire.as_bytes()).expect("legacy IBAN");
    assert_eq!(account.iban.as_ref().expect("IBAN").as_str(), &iban[..34]);
    let mut bytes = Vec::new();
    account
        .encode(&mut MessageWriter::new(&mut bytes), 1, Some(1))
        .expect("encode");
    assert_eq!(
        bytes,
        format!("HIUPD:1:6:1++{}+abc+++Meier'", &iban[..34]).as_bytes()
    );
}

/// H.1.2 reserves all optional repeated slots before a later populated field.
#[test]
fn account_extension_after_transaction_slots() {
    let mut wire = b"HIUPD:4:6:3+++customer+++Holder++++HKSAL:1".to_vec();
    wire.extend(std::iter::repeat_n(b'+', 999));
    wire.extend_from_slice(b"{\"Ver\"?:\"01.00\"}'");
    let a = roundtrip::<Hiupd6>(&wire);
    assert_eq!(a.permissions.len(), 1);
    assert_eq!(a.extension.as_deref(), Some(r#"{"Ver":"01.00"}"#));
}

/// Rejects legacy or malformed bodies rather than silently dropping fields.
#[test]
fn rejects_unsupported_layouts_and_invalid_fields() {
    /// Checks each malformed fixture against its concrete layout.
    fn reject<T: SegmentPayload>(fixtures: &[&str]) {
        for wire in fixtures {
            assert!(decode::<T>(wire.as_bytes()).is_err(), "accepted {wire}");
        }
    }
    reject::<Hibpa3>(&[
        "HIBPA:1:2:1+3+280:10020030+Bank+1+1+300'",
        "HIBPA:1:3:1+3+280:10020030+Bank+1+4+300'",
        "HIBPA:1:3:1+3+280:10020030+Bank+1+1+300:030'",
        "HIBPA:1:3:1+3+280:10020030+Bank+1+@1@1+300'",
        "HIBPA:1:3:1+3+280:10020030+Bank+1+1+300+0+0+0+1'",
    ]);
    reject::<Hiupa4>(&[
        "HIUPA:1:3:1+abc+2+0'",
        "HIUPA:1:4+abc+2+0'",
        "HIUPA:1:4:1+abc+2+3'",
        "HIUPA:1:4:1+abc+2+0+@0@'",
        "HIUPA:1:4:1+abc:xyz+2+0'",
        "HIUPA:1:4:1+abc+2+0++extension+extra'",
    ]);
    reject::<Hiupd6>(&[
        "HIUPD:1:5:1+++abc+++Meier'",
        "HIUPD:1:6:1+++id+++Holder++++HKSAL:4'",
        "HIUPD:1:6:1+++id+++Holder+++X'",
        "HIUPD:1:6:1+++id+++Holder+++Z:2,:EUR'",
        "HIUPD:1:6:1+++id+++Holder+++T:2,:eur'",
        "HIUPD:1:6:1+++id+++Holder+++T:2,'",
        "HIUPD:1:6:1+++id+++Holder+++T:1200,00:EUR'",
        "HIUPD:1:6:1+++id+++Holder+++T:2,:EUR+HKSAL:1:E'",
        "HIUPD:1:6:1+++id+++Holder++++HKSAL:1+short extension'",
        "HIUPD:1:6:1+++id+++Holder++++HKSAL:1++HKCCS:0'",
        "HIUPD:1:6:1+++id+++Holder++++HKSAL:@1@1'",
    ]);
}

/// A concrete decoder does not accept a structurally compatible wrong header.
#[test]
fn concrete_user_decoder_checks_schema() {
    for wire in ["HIUPA:1:3:1+abc+2+0'", "HIBPA:1:4:1+abc+2+0'"] {
        let parsed = parse_message(wire.as_bytes()).expect("valid wire syntax");
        assert!(matches!(
            parsed[0].decode_as::<Hiupa4>(),
            Err(DecodeError::WrongLayout { .. })
        ));
    }
}

/// Invalid parameter diagnostics do not disclose the customer's field values.
#[test]
fn invalid_user_parameter_is_redacted() {
    let err = decode::<Hiupa4>(b"HIUPA:1:4:1+customer-marker+2+invalid-marker'")
        .expect_err("invalid UPD usage");
    for diagnostic in [err.to_string(), format!("{err:?}")] {
        assert!(!diagnostic.contains("marker"));
    }
}

/// No bytes are appended when a constructed body violates the schema.
#[test]
fn outbound_errors_preserve_prior_segments() {
    let mut user = decode::<Hiupa4>(b"HIUPA:1:4:1+abc+1+0'").expect("valid UPD");
    user.name = Some("a".repeat(36));
    let mut bytes = b"prefix".to_vec();
    assert!(
        user.encode(&mut MessageWriter::new(&mut bytes), 1, Some(1))
            .is_err()
    );
    assert_eq!(bytes, b"prefix");

    let mut bank = decode::<Hibpa3>(b"HIBPA:1:3:1+3+280:10020030+Bank+1+1+300'").expect("bank");
    bank.languages.clear();
    assert!(
        bank.encode(&mut MessageWriter::new(&mut bytes), 1, Some(1))
            .is_err()
    );

    let mut account = decode::<Hiupd6>(b"HIUPD:1:6:1+++id+++Holder'").expect("account");
    account.account_type = Some(0);
    assert!(
        account
            .encode(&mut MessageWriter::new(&mut bytes), 1, Some(1))
            .is_err()
    );
    assert_eq!(bytes, b"prefix");
}
