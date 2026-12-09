//! Checks constraints selected by particular business tables on the write path.

mod schema_support;

use finster::{
    field::{BankId, NationalAccount, schema::codes::SepaCancellation},
    segments::{
        hi::Hiipe1,
        hk::{Hkdsw1, Hkdvk2, Hkfrd2, Hkipe1, Hkspa2},
    },
    wire::writer::MessageWriter,
};
use schema_support::{decode, encoded};

/// The objection table uses the strictly positive variant of the amount group.
#[test]
fn rejects_zero_objection_amount() {
    let mut objection =
        decode::<Hkdsw1>(b"HKDSW:3:1+++1,:EUR+++++++MD01++ID'").expect("valid objection");
    objection.betrag.as_mut().expect("amount").wert = "0,".parse().expect("decimal");
    assert!(encoded(&objection, 3, None).is_err());
}

/// HIIPE permits deletion and recall, not every dictionary cancellation code.
#[test]
fn enforces_cancellation_subset_in_both_directions() {
    let mut response = decode::<Hiipe1>(b"HIIPE:2:1:1+ID+4'").expect("permitted recall");
    assert_eq!(response.sepaccode, Some(SepaCancellation::Recall));
    response.sepaccode = Some(SepaCancellation::Revocation);
    assert!(encoded(&response, 2, Some(1)).is_err());
    assert!(decode::<Hiipe1>(b"HIIPE:2:1:1+ID+2'").is_err());
}

/// HKSPA reserves 999 account slots before the entry limit. Its nested bank
/// identifier must also retain the position of its omitted bank code.
#[test]
fn pads_bounded_repetitions() {
    let body = Hkspa2 {
        kontoverbindung: vec![NationalAccount {
            number: "123".into(),
            subaccount: None,
            bank: BankId {
                country: "280".parse().expect("country"),
                code: None,
            },
        }],
        maximale_anzahl_eintraege: Some(5),
        aufsetzpunkt: None,
    };
    let mut expected = b"HKSPA:7:2+123::280:".to_vec();
    expected.extend_from_slice(&[b'+'; 998]);
    expected.extend_from_slice(b"+5'");
    assert_eq!(encoded(&body, 7, None).expect("bounded accounts"), expected);
}

/// A supplied but empty mandatory account group cannot append a partial order.
#[test]
fn validation_is_atomic() {
    let mut layout = decode::<Hkipe1>(b"HKIPE:1:1+::::028:++descriptor+@0@'").expect("transfer");
    layout.kontoverbindung_international.kreditinstitutskennung = None;
    let mut buffer = b"preceding message".to_vec();
    assert!(
        MessageWriter::new(&mut buffer)
            .write_payload(1, None, &layout)
            .is_err()
    );
    assert_eq!(buffer, b"preceding message");
}

/// Applies the printed repetition and numeric bounds at their use sites.
#[test]
fn rejects_unrepresentable_fields() {
    let years = Hkfrd2 {
        kreditinstitutskennung: None,
        konto_depotnummer: None,
        jahr_der_gueltigkeit: vec![2024; 10],
    };
    assert!(encoded(&years, 1, None).is_err());
    let mut rate = decode::<Hkdvk2>(b"HKDVK:3:2+CHF+EUR'").expect("exchange rates request");
    for limit in [0, 10000] {
        rate.maximale_anzahl_eintraege = Some(limit);
        assert!(encoded(&rate, 3, None).is_err());
    }
}
