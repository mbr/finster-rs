//! Country-specific bank identifier profiles (Messages B.2 and E.5).

/// Checks the country and code after the caller validates the `an` repertoire
/// and length. For countries outside the supplied profiles, only the `ctr`
/// syntax is known here.
pub(super) fn valid(country: &str, code: &str) -> bool {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if country.len() != 3 || !digits(country) {
        return false;
    }
    let swift = matches!(code.len(), 8 | 11) && code.bytes().all(|b| b.is_ascii_alphanumeric());
    match country {
        "056" | "246" | "250" | "578" | "620" | "724" | "752" => code.is_empty(),
        "208" | "300" | "380" | "442" | "528" => swift,
        "280" => code.len() == 8 && digits(code),
        "372" | "826" => code.len() == 6 && digits(code),
        "352" => swift || (code.len() == 4 && digits(code)),
        "040" => swift || (code.len() == 5 && digits(code)),
        "438" => swift || (1..=5).contains(&code.chars().count()),
        "756" => swift || ((1..=5).contains(&code.len()) && digits(code)),
        _ => true,
    }
}
