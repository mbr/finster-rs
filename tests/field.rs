//! Public FinTS field syntax and representation checks.

use finster::{
    field::{
        Amount, BankId, Bic, CountryCode, CurrencyCode, Decimal, Error, Iban, NationalAccount,
    },
    parse_message,
    schema::layouts::Hkfrd2,
    serde::ser::to_body,
};

/// Canonical wire decimals retain their value and their exact spelling.
#[test]
fn exact_decimal_limits() {
    for (wire, coefficient, scale) in [
        ("0,", 0, 0),
        ("99999999999999,", 99_999_999_999_999, 0),
        ("0,0000000000001", 1, 13),
        ("100,002", 100_002, 3),
    ] {
        let n: Decimal = wire.parse().expect("canonical wrt");
        assert_eq!((n.coefficient(), n.scale()), (coefficient, scale));
        assert_eq!(n.to_string(), wire);
    }
    for wire in [
        "1",
        ",1",
        "01,",
        "1,0",
        "-1,",
        "1.1",
        "1,,",
        "1,\u{ff11}",
        "100000000000000,",
    ] {
        assert_eq!(wire.parse::<Decimal>(), Err(Error::Decimal));
    }
}

/// Construction shortens before checking wire width and never rounds.
#[test]
fn decimal_from_parts() {
    for (coefficient, scale, wire) in [
        (0, u8::MAX, "0,"),
        (100, 15, "0,0000000000001"),
        (999_999_999_999_990, 1, "99999999999999,"),
        (123_000, 4, "12,3"),
    ] {
        assert_eq!(Decimal::from_parts(coefficient, scale), wire.parse());
    }
    for (coefficient, scale) in [
        (1, u8::MAX),
        (1, 14),
        (100_000_000_000_000, 0),
        (u64::MAX, 10),
    ] {
        assert_eq!(Decimal::from_parts(coefficient, scale), Err(Error::Decimal));
    }
}

/// Codes retain wire width and validate shape rather than registry membership.
#[test]
fn codes_and_amount() {
    let country: CountryCode = "004".parse().expect("three digits");
    assert_eq!(country.as_str(), "004");
    assert_eq!(country.to_string(), "004");
    assert_eq!(CountryCode::GERMANY.as_str(), "280");
    let amount = Amount {
        value: "0,001".parse().expect("magnitude"),
        currency: "ZZZ".parse().expect("three letters"),
    };
    assert_eq!(amount.value.scale(), 3);
    assert_eq!(amount.currency.as_str(), "ZZZ");
    assert_eq!(amount.currency.to_string(), "ZZZ");
    for invalid in ["04", "0040", "0a4", "\u{ff11}"] {
        assert_eq!(invalid.parse::<CountryCode>(), Err(Error::CountryCode));
    }
    for invalid in ["EU", "EURO", "eur", "EU1", "\u{20ac}"] {
        assert_eq!(invalid.parse::<CurrencyCode>(), Err(Error::CurrencyCode));
    }
}

/// Only the German profile requires an eight-digit BLZ.
#[test]
fn german_blz_profile() {
    let segments = parse_message(b"HKFRD:1:2+280'").expect("bank inquiry");
    let mut bank = segments[0]
        .decode_as::<Hkfrd2>()
        .expect("version 2 permits a country without a bank code")
        .kreditinstitutskennung
        .expect("present bank");
    assert_eq!(bank.validate_german_blz(), Err(Error::GermanBlz));
    bank.code = Some("0000000X".into());
    assert_eq!(bank.validate_german_blz(), Err(Error::GermanBlz));
    bank.code = Some("01234567".into());
    assert_eq!(bank.validate_german_blz(), Ok(()));
    bank.country = "056".parse().expect("three digits");
    bank.code = None;
    assert_eq!(bank.validate_german_blz(), Ok(()));
}

/// Domestic identifiers allow 30 Latin-1 characters, but not padded values.
#[test]
fn domestic_account_text_bounds() {
    let mut account = NationalAccount {
        number: "\u{e4}".repeat(30),
        subaccount: None,
        bank: BankId {
            country: CountryCode::GERMANY,
            code: Some("00123456".into()),
        },
    };
    assert!(to_body(&(&account,)).is_ok());
    account.subaccount = Some("x".repeat(31));
    assert!(to_body(&(&account,)).is_err());
    account.subaccount = None;
    account.bank.code = Some(" padded".into());
    assert!(to_body(&(&account,)).is_err());
}

/// Identifier limits count decoded wire characters, not UTF-8 bytes.
#[test]
fn identifiers_use_fints_an_limits() {
    let text = "\u{e4}".repeat(34);
    let iban: Iban = text.parse().expect("34 Latin-1 characters");
    assert_eq!(iban.as_str(), text);
    assert_eq!(iban.to_string(), text);
    assert_eq!(format!("{text}a").parse::<Iban>(), Err(Error::Iban));
    let bic: Bic = "abc+def:ghi".parse().expect("11 unescaped characters");
    assert_eq!(bic.as_str(), "abc+def:ghi");
    assert_eq!(bic.to_string(), bic.as_str());
    assert_eq!("a".repeat(12).parse::<Bic>(), Err(Error::Bic));
    for invalid in ["", " leading", "trailing ", "x\ny", "\u{20ac}"] {
        assert_eq!(invalid.parse::<Iban>(), Err(Error::Iban));
        assert_eq!(invalid.parse::<Bic>(), Err(Error::Bic));
    }
}
