//! Wire-level checks for order inventories with opaque SEPA documents.

use super::{Error, ResponseSegments, account_matches, check_descriptor, hi, rows};
use crate::{field::business::sal::International, parse_message};

/// The order reference stays paired with its own status, even with embedded delimiters in the file.
#[test]
fn recall_reply_retains_file_and_reference_groups() {
    let data = parse_message(b"HICTD:9:1:4+DE02120300000000202051:BYLADEM1001+pain.008+@4@a'+?+order-7+first?:ref:2:1+second:3:3'").expect("bank reply");
    let response = ResponseSegments {
        data,
        codes: Vec::new(),
    };
    assert!(matches!(
        rows::<hi::Hicvb1>(&response),
        Err(Error::Decode(_))
    ));
    let rows = rows::<hi::Hictd1>(&response).expect("batch details");
    let [row] = rows.as_slice() else {
        panic!("expected one detail segment")
    };
    assert_eq!(row.sepa_pain_message, b"a'+?");
    assert_eq!(row.auftragsidentifikation, "order-7");
    assert_eq!(row.informationen_zur_referenz.len(), 2);
    assert_eq!(row.informationen_zur_referenz[0].referenz, "first:ref");
    assert_eq!(
        row.informationen_zur_referenz[1]
            .status_sepaauftrag
            .as_deref(),
        Some("3")
    );
    let wrong = International {
        iban: "DE89370400440532013000".parse().expect("IBAN"),
        bic: "BYLADEM1001".parse().expect("BIC"),
    };
    assert!(account_matches(&row.kontoverbindung_international, &wrong).is_err());
    assert!(check_descriptor(&["pain.001".into()], &row.sepa_descriptor).is_err());
}
