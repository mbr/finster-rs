//! Checks product-specific HIKIF fields against independent positional fixtures.

use std::fmt::Debug;

use finster::{
    business::{
        Error, encode,
        kif::{
            Hikif4, Hikif5, Hikif6, Hikif7,
            codes::Period,
            details::{BonusTier, Charge},
        },
    },
    parse_message,
    segments::SegmentPayload,
    serde::{de::from_body, ser::to_body},
    wire::ParsedSegment,
};
use serde::{Serialize, de::DeserializeOwned};

/// Places a product group at its one-based wire position (header is one).
fn body(kind: u8, position: usize, detail: &str) -> String {
    format!(
        "+DE89370400440532013000:COBADEFFXXX+{kind}+Ann{}{detail}",
        "+".repeat(position - 4)
    )
}

/// Parses a fixture with a reference to the requesting segment.
fn segment<T: SegmentPayload>(body: &str) -> (String, ParsedSegment) {
    let wire = format!("HIKIF:8:{}:3{body}'", T::VERSION);
    let [seg] = parse_message(wire.as_bytes())
        .expect("valid fixture syntax")
        .try_into()
        .expect("one segment");
    (wire, seg)
}

/// Requires both decoders to agree and both encoders to retain all positions.
fn check<T>(body: &str) -> T
where
    T: SegmentPayload<DecodeError = Error> + Debug + Eq + Serialize + DeserializeOwned,
{
    let (wire, seg) = segment::<T>(body);
    let value = from_body::<T>(&seg).expect("valid Serde product details");
    assert_eq!(seg.decode_as::<T>().expect("valid report"), value);
    assert_eq!(to_body(&value).expect("encode body"), body.as_bytes());
    assert_eq!(
        encode(&value, 8, Some(3)).expect("encode report"),
        wire.as_bytes()
    );
    value
}

/// Checks that invalid product fields do not survive either decoder.
fn reject<T: SegmentPayload<DecodeError = Error> + DeserializeOwned>(body: &str) {
    let (_, seg) = segment::<T>(body);
    assert!(from_body::<T>(&seg).is_err(), "Serde accepted {body}");
    assert!(seg.decode_as::<T>().is_err(), "report accepted {body}");
}

/// Distinguishes shortened savings terms from complete two-position bonus rows.
#[test]
fn legacy_savings_bonus_rows() {
    let terms = "20240229::20,:EUR::::::Bonus?+plan:1,5:6:12";
    let report = check::<Hikif4>(&body(10, 29, &format!("{terms}:1:2,5:2:")));
    let savings = report.contract.savings.expect("savings");
    assert_eq!(savings.terms.remarks.as_deref(), Some("Bonus+plan"));
    assert_eq!(savings.terms.lockout_period, Some(12));
    let [first, second] = savings.bonus.as_slice() else {
        panic!("two bonus years")
    };
    assert_eq!(first.year, Some(1));
    assert_eq!(first.rate.as_ref().expect("bonus rate").to_string(), "2,5");
    assert_eq!(second.year, Some(2));
    assert_eq!(second.rate, None);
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
    let mut report = check::<Hikif7>(&body(19, 28, &detail));
    let savings = report.contract.savings.as_mut().expect("savings");
    assert_eq!(
        savings.withdrawal.advance_interest.as_deref(),
        Some("Early:access")
    );
    assert!(savings.bonus.is_empty());
    let [first, second] = savings.conditions.as_slice() else {
        panic!("two condition tiers")
    };
    assert_eq!(
        first.to.as_ref().expect("upper bound").value.to_string(),
        "99,"
    );
    assert_eq!(
        second.from.as_ref().expect("lower bound").value.to_string(),
        "100,"
    );
    assert!(second.to.is_none());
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
    let mut report = check::<Hikif5>(&body(21, 29, &format!("{terms}:{accounts}")));
    let deposit = report.contract.term_deposit.as_mut().expect("deposit");
    assert_eq!(deposit.interest_period, Some(Period::Quarterly));
    assert_eq!(deposit.repayment_period, Some(Period::Monthly));
    assert_eq!(deposit.term_months, Some(48));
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
    deposit.interest_due = Some("0230".into());
    assert!(to_body(&report).is_err());
}

/// Loan guarantee expiry is present exactly when the limiting flag is true.
#[test]
fn loan_guarantee_and_creditor() {
    let prefix = format!("1000,:EUR{}0,5:", ":".repeat(35));
    let creditor = "DE89370400440532013000:COBADEFFXXX:::::Bank?+Co";
    let detail = format!("{prefix}J:20280229:{creditor}");
    let mut report = check::<Hikif6>(&body(41, 30, &detail));
    let loan = report.contract.loan.as_mut().expect("loan");
    assert_eq!(loan.limited, Some(true));
    assert_eq!(
        loan.limited_until.expect("expiry").to_string(),
        "2028-02-29"
    );
    assert_eq!(loan.creditor_name.as_deref(), Some("Bank+Co"));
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
