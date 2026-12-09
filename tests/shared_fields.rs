//! Checks that unrelated codecs expose the same financial field types.

use finster::{
    business::{
        Business,
        sal::{BalanceAccount, Sal},
    },
    field::Amount,
    schema::layouts::HkppdV1,
    typed::{Body, parse_message},
};

/// The `btg` in a prepaid top-up uses the same units as a booked balance.
#[test]
fn compares_amounts_across_generated_and_handwritten_segments() {
    let segments = parse_message(
        b"HKPPD:3:1+123::280:10020030+3+0123456789+10,25:EUR'\
          HISAL:4:6:3+123::280:10020030+Giro+EUR+C:10,25:EUR:20240531'",
    )
    .expect("valid segment bodies");
    let Body::Schema(schema) = &segments[0].body else {
        panic!("expected a generated top-up")
    };
    let top_up = schema.get::<HkppdV1>().expect("top-up v1");
    let prepaid: &Amount = &top_up.ladebetrag_prepaid;
    let Body::Business(Business::Balance(Sal::Response { data, .. })) = &segments[1].body else {
        panic!("expected a balance report")
    };
    let BalanceAccount::V6(domestic) = &data.account else {
        panic!("expected a domestic account")
    };
    assert_eq!(domestic, &top_up.kontoverbindung_auftraggeber);
    assert_eq!(prepaid, &data.booked.amount);
    assert_eq!(
        (prepaid.value.coefficient(), prepaid.value.scale()),
        (1025, 2)
    );
    assert_eq!(prepaid.currency.as_str(), "EUR");
}
