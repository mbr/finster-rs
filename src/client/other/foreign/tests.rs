//! Offline fixtures for the country-specific HKAOM preflight and receipt.

mod dialog;

use super::{ForeignTransfer, receipt};
use crate::{
    dialog::request::{ResponseCode, ResponseSegments},
    field::{Amount, BankId, CountryCode, NationalAccount},
    parse_message,
    segments::{Segment, hi::Hiaoms2},
    wire::writer::MessageWriter,
};

/// Builds the customer's euro payment to an example Belgian IBAN.
fn transfer() -> ForeignTransfer {
    ForeignTransfer {
        sender: "Test Sender".into(),
        iban: "BE68539007547034".parse().expect("fixture IBAN"),
        bank: "Test Bank".into(),
        beneficiary: "Test Recipient".into(),
        amount: Amount {
            value: "12500,".parse().expect("fixture amount"),
            currency: "EUR".parse().expect("fixture currency"),
        },
        purpose: Some("Invoice 2".into()),
    }
}

/// Returns the authenticated ordering account from the fixture directory.
fn account() -> NationalAccount {
    NationalAccount {
        number: "123".into(),
        subaccount: None,
        bank: BankId {
            country: CountryCode::GERMANY,
            code: Some("12345678".into()),
        },
    }
}

/// Decodes the country parameters as delivered in the bank dialog.
fn parameters(fields: &str) -> Hiaoms2 {
    let wire = format!("HIAOMS:4:2:3+1+1+0+{fields}'");
    parse_message(wire.as_bytes()).expect("fixture wire")[0]
        .decode_as()
        .expect("fixture BPD")
}

#[test]
fn bpd_selects_iban_layout_and_shared_fees() {
    let bpd = parameters("J:040;35;35;35;35:056;35;35;35;35");
    let order = transfer().order(account(), &bpd).expect("allowed");
    let mut bytes = Vec::new();
    Segment::new(4, order)
        .write_to(&mut MessageWriter::new(&mut bytes))
        .expect("serializable order");
    assert_eq!(bytes, b"HKAOM:4:2+123::280:12345678+Test Sender++BE68539007547034+Test Bank+Test Recipient+12500,:EUR+2+Invoice 2'");
}

#[test]
fn rejects_unsupported_ambiguous_or_exceeded_limits() {
    for fields in [
        "N:056;35;35;35;35",
        "J:040;35;35;35;35",
        "J:056;35;35;35;35:056;1;1;1;1",
        "J:056;35;35;35;35;10,;EUR",
        "J:056;35;35;35;3",
    ] {
        assert!(transfer().order(account(), &parameters(fields)).is_err());
    }
    let bpd = parameters("J:056;35;35;35;35");
    let mut invalid = transfer();
    invalid.amount.value = "12500,01".parse().expect("valid decimal");
    assert!(invalid.order(account(), &bpd).is_err());
    let mut invalid = transfer();
    invalid.iban = "BE68539007547035".parse().expect("valid wire syntax");
    assert!(invalid.order(account(), &bpd).is_err());
}

#[test]
fn reporting_warning_is_not_acceptance_or_permission_to_resubmit() {
    let reply = |codes: &[&str]| ResponseSegments {
        data: vec![],
        codes: codes
            .iter()
            .map(|code| ResponseCode::new((*code).into(), "Bank response".into()))
            .collect(),
    };
    assert!(receipt(reply(&["3710"])).is_err());
    assert!(receipt(reply(&["0010", "3040"])).is_err());
    assert!(receipt(reply(&["0020", "0010", "3710"])).is_err());
    assert!(
        receipt(reply(&["0010", "3710"]))
            .expect("accepted")
            .reporting_notice
    );
}
