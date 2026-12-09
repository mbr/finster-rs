//! Country-specific bank identifier profiles (Messages B.2 and E.5).

use crate::{business::Error, field::BankId};

/// Applies national bank identifier constraints after the `an` repertoire and
/// length have been checked. Other countries have no known profile here.
pub(super) fn validate(bank: &BankId) -> Result<(), Error> {
    let code = bank.code.as_deref().unwrap_or_default();
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let swift = matches!(code.len(), 8 | 11) && code.bytes().all(|b| b.is_ascii_alphanumeric());
    match bank.country.as_str() {
        "056" | "246" | "250" | "578" | "620" | "724" | "752" => code.is_empty(),
        "208" | "300" | "380" | "442" | "528" => swift,
        "280" => return bank.validate_german_blz().map_err(Error::from),
        "372" | "826" => code.len() == 6 && digits(code),
        "352" => swift || (code.len() == 4 && digits(code)),
        "040" => swift || (code.len() == 5 && digits(code)),
        "438" => swift || (1..=5).contains(&code.chars().count()),
        "756" => swift || ((1..=5).contains(&code.len()) && digits(code)),
        _ => true,
    }
    .then_some(())
    .ok_or(Error::Invalid("invalid national bank code"))
}
