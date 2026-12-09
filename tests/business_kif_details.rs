//! Checks product-specific HIKIF fields against independent positional fixtures.

use finster::{
    field::business::kif::details::{BonusTier, Charge},
    parse_message,
    segments::{
        DecodeError, SegmentPayload,
        hi::{Hikif4, Hikif5, Hikif6, Hikif7},
    },
    serde::ser::to_body,
};

/// Places a product group at its one-based wire position (header is one).
fn body(kind: u8, position: usize, detail: &str) -> String {
    format!(
        "+DE89370400440532013000:COBADEFFXXX+{kind}+Ann{}{detail}",
        "+".repeat(position - 4)
    )
}

/// Parses a fixture with a reference to the requesting segment.
fn decode<T: SegmentPayload>(body: &str) -> Result<T, DecodeError> {
    let wire = format!("HIKIF:8:{}:3{body}'", T::VERSION);
    parse_message(wire.as_bytes()).expect("valid fixture syntax")[0].decode_as()
}

/// Rejects a report with invalid product fields.
fn reject<T: SegmentPayload>(body: &str) {
    assert!(decode::<T>(body).is_err(), "report accepted {body}");
}

/// Distinguishes shortened savings terms from complete two-position bonus rows.
#[test]
fn version_four_savings_bonus_rows() {
    let terms = "20240229::20,:EUR::::::Bonus?+plan:1,5:6:12";
    let report = decode::<Hikif4>(&body(10, 29, &format!("{terms}:1:2,5:2:"))).expect("bonus rows");
    let savings = report.contract.savings.expect("savings");
    assert_eq!(savings.bonus.len(), 2);
    assert_eq!(savings.bonus[1].year, Some(2));
    for suffix in [":1:2,5:2", ":1:2,5:::3:4,"] {
        reject::<Hikif4>(&body(10, 29, &format!("{terms}{suffix}")));
    }
}

/// Places condition rows after the withdrawal extension and all 99 bonus slots.
#[test]
fn extended_savings_conditions_and_fees() {
    let withdrawal = format!("{}Early?:access:25,:EUR", ":".repeat(13));
    let conditions = "1,5:0,:EUR:99,:EUR:2,:100,:EUR::";
    let fees = "+++Service:Call:::3:Letter:2,:EUR:";
    let detail = format!("{withdrawal}{}{conditions}{fees}", ":".repeat(99 * 2 + 1));
    let mut report = decode::<Hikif7>(&body(19, 28, &detail)).expect("savings conditions");
    let savings = report.contract.savings.as_mut().expect("savings");
    assert!(savings.bonus.is_empty());
    assert_eq!(savings.conditions.len(), 2);
    let [count, amount] = report.fees[0].items.as_slice() else {
        panic!("two fee items")
    };
    assert_eq!(count.charge, Charge::Count(3));
    assert!(matches!(&amount.charge, Charge::Amount(a) if a.value.to_string() == "2,"));
    let mixed = format!("{withdrawal}:1:3,{}{conditions}", ":".repeat(98 * 2 + 1));
    reject::<Hikif7>(&body(19, 28, &mixed));
    savings.bonus.push(BonusTier {
        year: Some(1),
        rate: None,
    });
    assert!(to_body(&report).is_err());
}

/// Term deposit payout and interest accounts each occupy six positions.
#[test]
fn term_deposit_nested_accounts_and_due_dates() {
    let terms =
        "500,:EUR:20240229:20280229:3,:C:1:4:0229:48:20250301:0:0301:20,:EUR:450,:EUR:530,:EUR";
    let accounts = "::12345::280:37040044:DE89370400440532013000:COBADEFFXXX::::";
    let mut report =
        decode::<Hikif5>(&body(21, 29, &format!("{terms}:{accounts}"))).expect("deposit accounts");
    let deposit = report.contract.term_deposit.as_mut().expect("deposit");
    assert_eq!(
        deposit.interest_account.as_ref(),
        Some(&report.contract.account)
    );
    assert!(deposit.payout_account.is_some());
    reject::<Hikif5>(&body(
        21,
        29,
        &format!("{terms}:{}", accounts.trim_end_matches(':')),
    ));
    reject::<Hikif5>(&body(21, 29, "10,:EUR:20240229::2,:G"));
    deposit.interest_due = Some("0230".into());
    assert!(to_body(&report).is_err());
}

/// Loan guarantee expiry is present exactly when the limiting flag is true.
#[test]
fn loan_guarantee_and_creditor() {
    let prefix = format!("1000,:EUR{}0,5:", ":".repeat(35));
    let creditor = "DE89370400440532013000:COBADEFFXXX:::::Bank?+Co";
    let detail = format!("{prefix}J:20280229:{creditor}");
    let mut report = decode::<Hikif6>(&body(41, 30, &detail)).expect("limited loan");
    let loan = report.contract.loan.as_mut().expect("loan");
    assert_eq!(
        loan.creditor_account.as_ref(),
        Some(&report.contract.account)
    );
    for ending in ["J", "N:20280229", ":20280229"] {
        reject::<Hikif6>(&body(41, 30, &format!("{prefix}{ending}")));
    }
    loan.limited = Some(false);
    assert!(to_body(&report).is_err());
}
