//! Business constraints checked against decoded term deposit wire records.

use super::{
    OrderStatus,
    model::{Amendment, Deposit, Maturity, Offer, Opening},
    status,
};
use crate::{
    client::capabilities::Capabilities,
    dialog::request::{ResponseCode, ResponseSegments},
    field::Amount,
    parse_message,
    segments::{
        SegmentPayload,
        hi::{Hifgas4, Hifgb4, Hifgk3, Hifgns4},
    },
};

/// Decodes a bank fixture with its segment reference intact.
fn decode<P: SegmentPayload>(wire: &[u8]) -> P {
    parse_message(wire).expect("wire framing")[0]
        .decode_as()
        .expect("bank payload")
}

/// Creates a holding with distinguishable funding, principal and interest accounts.
fn holding(status: &str, next: &str) -> Deposit {
    let caps = Capabilities::from_init(
        &parse_message(b"HIUPD:8:6:4+1::280:10020030++12345+1+EUR+Holder'")
            .expect("account framing"),
    )
    .expect("account snapshot");
    let wire = format!(
        "HIFGB:8:4:3+1::280:10020030+R42+1000,:EUR+20260401:20261001:2,5:A+2::280:10020030+J+2+1+3::280:10020030+4::280:10020030+V1:20260310:120000++{status}{next}'"
    );
    Deposit(
        decode::<Hifgb4>(wire.as_bytes()),
        *caps.accounts().next().expect("account").0,
    )
}

/// Rejects active-opening revocation and reproduces pending renewal instructions.
#[test]
fn revoke_matching_period_only() {
    assert!(holding("1", "").revoke_opening().is_err());
    let open = holding("2", "").revoke_opening().expect("pending opening");
    assert_eq!(open.kontraktreferenz.as_deref(), Some("R42"));
    assert!(holding("1", "").revoke_renewal().is_err());
    let cancel = holding("1", "+6:1500,:EUR:1")
        .revoke_renewal()
        .expect("pending renewal");
    assert_eq!(cancel.prolongation.prolongationslaufzeit, 6);
    assert_eq!(
        cancel.prolongation.anlagebetrag_neu.value.to_string(),
        "1500,"
    );
    assert_eq!(cancel.anlagebetrag.value.to_string(), "1000,");
}

/// Omits forbidden fields while retaining or clearing changeable instructions.
#[test]
fn amendment_uses_permissions_and_preserves_principal() {
    let params = || decode::<Hifgas4>(b"HIFGAS:4:4:3+1+1+1+N:J:N:J:J'");
    let change = Amendment {
        interest: Some(None),
        ..Default::default()
    };
    let request = holding("1", "")
        .amend(change, params())
        .expect("allowed change");
    assert!(request.belastungskonto.is_none());
    assert_eq!(
        request.wiederanlagekennzeichen.expect("unchanged").as_str(),
        "2"
    );
    assert_eq!(request.ausbuchungskonto.expect("unchanged").number, "3");
    assert!(request.zinsgutschriftkonto.is_none());
    assert!(request.kontoauszugskennzeichen.is_none());
    assert_eq!(request.anlagebetrag.value.to_string(), "1000,");
    assert!(
        holding("2", "")
            .amend(Amendment::default(), params())
            .is_err()
    );
}

/// Checks currency and decimal boundaries against the selected quotation version.
#[test]
fn opening_respects_amount_tier() {
    let request = |value: &str| {
        let quote = decode::<Hifgk3>(
            b"HIFGK:7:3:3+V7:20260310:120000+20260401:20261001:2,5:A:999,99:EUR:1200,:EUR'",
        );
        let currency = "EUR".parse().expect("currency");
        let offer = Offer {
            currency,
            version: quote.version_der_konditionen,
            tier: quote.festgeldkondition.into_iter().next().expect("tier"),
        };
        let open = Opening {
            amount: Amount {
                value: value.parse().expect("amount"),
                currency,
            },
            own_account: true,
            maturity: Maturity::PayOut,
            existing_account: None,
            reference: None,
            statements: None,
            payout: None,
            interest: None,
        };
        open.request(
            holding("1", "").0.belastungskonto,
            offer,
            decode::<Hifgns4>(b"HIFGNS:4:4:3+1+1+1+N:N:N:1'"),
        )
    };
    assert!(request("999,989").is_err());
    assert!(request("1200,01").is_err());
    let open = request("999,99").expect("inclusive minimum");
    assert_eq!(open.version_der_konditionen.konditionenversion, "V7");
}

/// Never treats continuation or an empty acknowledgement as mutation success.
#[test]
fn distinguishes_acceptance_from_execution() {
    let mut reply = ResponseSegments::new();
    assert!(status(&reply).is_err());
    reply
        .codes
        .push(ResponseCode::new("0010".into(), "Accepted".into()));
    assert_eq!(status(&reply).expect("accepted"), OrderStatus::Accepted);
    reply.codes = vec![ResponseCode::new("0020".into(), "Executed".into())];
    assert_eq!(status(&reply).expect("executed"), OrderStatus::Executed);
    for incomplete in ["3000", "3040"] {
        reply
            .codes
            .push(ResponseCode::new(incomplete.into(), "Incomplete".into()));
        assert!(super::revocation(&reply).is_err());
        reply.codes.pop();
    }
}
