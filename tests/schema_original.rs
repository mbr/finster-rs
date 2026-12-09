//! Checks documented business packets and the boundaries of their layouts.

mod schema_support;

use finster::segments::{
    SegmentPayload,
    hi::{Hieka3, Hippb1, Hippds2, Hippes1, Hiszt1},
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

/// Checks the seventh provider slot (GV p. 888) in a nested parameter DEG.
fn check_nested_provider<T: SegmentPayload>(prefix: &str) {
    let range = format!("{prefix}3:Mobile:Card:J:5:50");
    let padded = format!("{range}:'");
    let params = decode::<T>(padded.as_bytes()).expect("complete nested provider");
    assert_eq!(
        encoded(&params, 4, Some(3)).expect("parameters"),
        padded.as_bytes()
    );
    assert!(decode::<T>(format!("{range}'").as_bytes()).is_err());
}

/// Formals H.1.2 forbids shortening nested DEGs; H.1.5 permits it at group level.
#[test]
fn free_amount_provider_width_depends_on_nesting() {
    check_nested_provider::<Hippds2>("HIPPDS:4:2:3+1+1+1+");
    check_nested_provider::<Hippes1>("HIPPES:4:1:3+1+1+1+2:90:0103:0199:::");

    let order = decode::<Hippb1>(
        b"HIPPB:4:1:3+DE89370400440532013000:COBADEFFXXX+01701234567+10,:EUR+id+20260430:M:1:99+J+3:Mobile:Card:J:5:50'",
    ).expect("top-level provider with omitted list of fixed amounts");
    assert_eq!(
        order.providermerkmale[0].maximaler_ladebetrag_prepaid,
        Some(50)
    );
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
