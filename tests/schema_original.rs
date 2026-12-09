//! Checks documented business packets and the boundaries of their layouts.

mod schema_support;

use finster::segments::{
    hi::{Hieka3, Hiszt1},
    hk::{Hkdvk2, Hkfrd2, Hkipe1, Hkwpi3},
};
use schema_support::{decode, encoded};

/// Uses the literal examples on PDF pages 145, 148 and 158 of FinTS 3.0 Formals.
#[test]
fn decodes_formals_examples() {
    let rates = decode::<Hkdvk2>(b"HKDVK:3:2+CHF+EUR'").expect("exchange rates request");
    assert_eq!(rates.abrechnungswaehrung.as_str(), "EUR");
    let years =
        decode::<Hkfrd2>(b"HKFRD:3:2+280:10020030+1234567+2002+2003'").expect("exemption request");
    assert_eq!(years.jahr_der_gueltigkeit, [2002, 2003]);
    assert!(decode::<Hkwpi3>(b"HKWPI:4:3++2:723600'").is_ok());
}

/// Changes only the mandatory currency, its framing, or the security reference width.
#[test]
fn rejects_malformed_documented_layouts() {
    assert!(decode::<Hkdvk2>(b"HKDVK:3:2+CHF'").is_err());
    assert!(decode::<Hkdvk2>(b"HKDVK:3:2+CHF+@3@EUR'").is_err());
    assert!(decode::<Hkwpi3>(b"HKWPI:4:3++2:723600:unexpected'").is_err());
}

/// Bank statements require a reference; HISZT instead carries an unreferenced local time.
#[test]
fn follows_response_specific_reference_rules() {
    let statement =
        decode::<Hieka3>(b"HIEKA:4:3:2+1+20240229+@1@'+line\r\nline'").expect("statement");
    assert!(encoded(&statement, 4, None).is_err());
    let time = decode::<Hiszt1>(b"HISZT:3:1+20250131:125959+MEZ'").expect("server time");
    assert!(encoded(&time, 3, Some(1)).is_err());
    assert!(decode::<Hiszt1>(b"HISZT:3:1:1+20250131:125959+MEZ'").is_err());
    assert!(decode::<Hiszt1>(b"HISZT:3:1+20250131:125960+MEZ'").is_err());
}

/// HKIPE embeds a fixed-width bank group and requires a framed SEPA document.
#[test]
fn rejects_malformed_transfer_groups() {
    assert!(decode::<Hkipe1>(b"HKIPE:1:1+::::028++descriptor+@0@'").is_err());
    assert!(decode::<Hkipe1>(b"HKIPE:1:1+::::028:++descriptor+text'").is_err());
}

/// Empty transmitted slots count toward the nine-year limit, unlike omitted tail slots.
#[test]
fn counts_physical_year_slots() {
    let body = decode::<Hkfrd2>(b"HKFRD:3:2+++2001++2003++++++'").expect("nine year slots");
    assert_eq!(
        encoded(&body, 3, None).expect("compact repeated years"),
        b"HKFRD:3:2+++2001+2003'"
    );
    assert!(decode::<Hkfrd2>(b"HKFRD:3:2+++2001++2003+++++++'").is_err());
}
