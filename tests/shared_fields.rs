//! Checks that unrelated codecs expose the same financial field types.

use finster::{business::sal::Hisal6, field::Amount, parse_message, schema::layouts::Hkppd1};

/// The `btg` in a prepaid top-up uses the same units as a booked balance.
#[test]
fn compares_amounts_across_generated_and_handwritten_segments() {
    let segments = parse_message(
        b"HKPPD:3:1+123::280:10020030+3+0123456789+10,25:EUR'\
          HISAL:4:6:3+123::280:10020030+Giro+EUR+C:10,25:EUR:20240531'",
    )
    .expect("valid segment bodies");
    let top_up = segments[0].decode_as::<Hkppd1>().expect("top-up v1");
    let prepaid: &Amount = &top_up.ladebetrag_prepaid;
    let data = segments[1].decode_as::<Hisal6>().expect("balance report");
    assert_eq!(data.account, top_up.kontoverbindung_auftraggeber);
    assert_eq!(prepaid, &data.report.booked.amount);
    assert_eq!(
        (prepaid.value.coefficient(), prepaid.value.scale()),
        (1025, 2)
    );
    assert_eq!(prepaid.currency.as_str(), "EUR");
}
