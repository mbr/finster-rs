//! Interprets MT 536 instrument movements (FinTS financial data formats C.5).

use super::{
    Instrument, ParseError, Sequence, SignedMoney, StatementTime, decimal, instrument, money,
    timestamp,
};
use crate::field::{Amount, Decimal};

/// A custody account movement and the valuations reported alongside it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transaction {
    /// Security to which the movement belongs.
    pub instrument: Instrument,
    /// Reported market or indicative price.
    pub price: Option<Price>,
    /// Source of the price, optionally including a market identifier.
    pub price_source: Option<String>,
    /// Time of the price observation.
    pub price_time: Option<StatementTime>,
    /// Ordered opening, closing, and interim balances.
    pub balances: Vec<Balance>,
    /// Booking information, absent when the bank omits `TRANSDET`.
    pub details: Option<TransactionDetails>,
}

/// Security price with its valuation basis.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Price {
    /// Whether this is an indicative rather than market price.
    pub indicative: bool,
    /// Quoted percentage or amount.
    pub value: PriceValue,
}

/// Denomination of a quoted security price.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PriceValue {
    /// Percentage of face value.
    Percent(Decimal),
    /// Price denominated in a currency.
    Actual(Amount),
}

/// Magnitude measured in pieces or face amount.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Quantity {
    /// Number of pieces.
    Units(Decimal),
    /// Nominal amount.
    FaceAmount(Decimal),
}

/// A reported security balance at a particular stage of the period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Balance {
    /// Stage at which the balance applies.
    pub stage: BalanceStage,
    /// Whether the reported quantity is negative.
    pub negative: bool,
    /// Balance magnitude.
    pub quantity: Quantity,
}

/// Timing of a reported security balance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BalanceStage {
    /// First opening balance.
    Opening,
    /// Interim opening balance.
    InterimOpening,
    /// Final closing balance.
    Closing,
    /// Interim closing balance.
    InterimClosing,
}

/// Booking and settlement information from a transaction detail sequence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionDetails {
    /// Magnitude of the security movement, independent of direction.
    pub quantity: Quantity,
    /// Reported number of interest accrual days.
    pub accrued_days: Option<i16>,
    /// Signed booked cash amount.
    pub posted: Option<SignedMoney>,
    /// Signed accrued interest amount.
    pub accrued_interest: Option<SignedMoney>,
    /// Activity underlying the transaction.
    pub activity: Activity,
    /// Direction of the security movement, not the cash movement.
    pub direction: Direction,
    /// Effective settlement date, with time if reported.
    pub effective: StatementTime,
    /// Value date, with time if reported.
    pub value_date: Option<StatementTime>,
    /// Whether this reverses a previous movement.
    pub reversal: bool,
    /// Free text describing the transaction.
    pub narrative: Option<String>,
}

/// Underlying activity of a security movement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Activity {
    /// Borrowing or lending.
    Loan,
    /// Collateral activity.
    Collateral,
    /// Corporate action.
    CorporateAction,
    /// Clearing or settlement.
    Settlement,
}

/// Direction of the security leg.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// Securities received by the account.
    Receipt,
    /// Securities delivered from the account.
    Delivery,
}

/// Assigns a singleton field without silently overwriting a previous value.
fn assign<T>(slot: &mut Option<T>, value: T) -> Result<(), ParseError> {
    if slot.replace(value).is_some() {
        return Err(ParseError::Invalid("duplicate MT536 field"));
    }
    Ok(())
}

/// Splits the qualifier and value on a qualified field.
fn qualified(s: &str) -> Result<(&str, &str), ParseError> {
    s.strip_prefix(':')
        .and_then(|v| v.split_once("//"))
        .ok_or(ParseError::Invalid("MT536 qualifier"))
}

/// Parses a quantity with an optional negative sign only where allowed.
fn quantity(s: &str, signed: bool) -> Result<(bool, Quantity), ParseError> {
    let (kind, raw) = s
        .split_once('/')
        .ok_or(ParseError::Invalid("MT536 quantity"))?;
    let magnitude = if signed {
        raw.strip_prefix('N').unwrap_or(raw)
    } else {
        raw
    };
    let value = decimal(magnitude)?;
    let quantity = match kind {
        "FAMT" => Quantity::FaceAmount(value),
        "UNIT" => Quantity::Units(value),
        _ => return Err(ParseError::Invalid("MT536 quantity denomination")),
    };
    Ok((raw != magnitude, quantity))
}

/// Interprets a transaction detail sequence without borrowing adjacent fields.
fn details(seq: &Sequence) -> Result<TransactionDetails, ParseError> {
    let mut quantity_value = None;
    let mut accrued_days = None;
    let mut posted = None;
    let mut accrued_interest = None;
    let mut activity = None;
    let mut direction = None;
    let mut payment = None;
    let mut effective = None;
    let mut value_date = None;
    let mut reversal = None;
    let mut narrative = None;
    if !seq.children.is_empty() {
        return Err(ParseError::Invalid("unexpected TRANSDET subsequence"));
    }
    for field in &seq.fields {
        let (qualifier, value) = qualified(&field.value)?;
        let tag = field.tag.as_str();
        match (tag, qualifier) {
            ("36B", "PSTA") => assign(&mut quantity_value, quantity(value, false)?.1)?,
            ("99A", "DAAC") => {
                let digits = value.strip_prefix('N').unwrap_or(value);
                if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(ParseError::Invalid("MT536 interest days"));
                }
                let days: i16 = digits
                    .parse()
                    .map_err(|_| ParseError::Invalid("MT536 interest days"))?;
                assign(
                    &mut accrued_days,
                    if value.starts_with('N') { -days } else { days },
                )?;
            }
            ("19A", "PSTA") => assign(&mut posted, money(value)?)?,
            ("19A", "ACRU") => assign(&mut accrued_interest, money(value)?)?,
            ("22F", "TRAN") => assign(
                &mut activity,
                match value {
                    "BOLE" => Activity::Loan,
                    "COLL" => Activity::Collateral,
                    "CORP" => Activity::CorporateAction,
                    "SETT" => Activity::Settlement,
                    _ => return Err(ParseError::Invalid("MT536 activity")),
                },
            )?,
            ("22H", "REDE") => assign(
                &mut direction,
                match value {
                    "RECE" => Direction::Receipt,
                    "DELI" => Direction::Delivery,
                    _ => return Err(ParseError::Invalid("MT536 delivery indicator")),
                },
            )?,
            ("22H", "PAYM") if value == "FREE" => assign(&mut payment, ())?,
            ("98A" | "98C", "ESET") => assign(&mut effective, timestamp(value, tag == "98C")?)?,
            ("98A" | "98C", "SETT") => assign(&mut value_date, timestamp(value, tag == "98C")?)?,
            ("25D", "MOVE") if value == "REVE" => assign(&mut reversal, ())?,
            ("70E", "TRDE")
                if !value.is_empty()
                    && value.split('\n').count() <= 10
                    && value.split('\n').all(|line| line.chars().count() <= 35) =>
            {
                assign(&mut narrative, value.to_owned())?
            }
            _ => return Err(ParseError::Invalid("unsupported MT536 transaction detail")),
        }
    }
    payment.ok_or(ParseError::Invalid("missing MT536 payment indicator"))?;
    Ok(TransactionDetails {
        quantity: quantity_value.ok_or(ParseError::Invalid("missing MT536 posted quantity"))?,
        activity: activity.ok_or(ParseError::Invalid("missing MT536 activity"))?,
        direction: direction.ok_or(ParseError::Invalid("missing MT536 direction"))?,
        effective: effective.ok_or(ParseError::Invalid("missing MT536 effective date"))?,
        accrued_days,
        posted,
        accrued_interest,
        value_date,
        reversal: reversal.is_some(),
        narrative,
    })
}

/// Extracts the optional booking details after the required reference block.
fn booking(tran: &Sequence) -> Result<Option<TransactionDetails>, ParseError> {
    let (link, rest) = tran
        .children
        .split_first()
        .ok_or(ParseError::Invalid("missing MT536 LINK"))?;
    if !tran.fields.is_empty()
        || link.name != "LINK"
        || !link.children.is_empty()
        || link.fields.len() != 1
        || link.one("20C")? != ":RELA//NONREF"
    {
        return Err(ParseError::Invalid("MT536 transaction link"));
    }
    match rest {
        [] => Ok(None),
        [seq] if seq.name == "TRANSDET" => details(seq).map(Some),
        _ => Err(ParseError::Invalid("MT536 transaction subsequences")),
    }
}

/// Parses prices and security balances within a single instrument sequence.
pub(super) fn parse(fin: &Sequence) -> Result<Transaction, ParseError> {
    let mut price = None;
    let mut price_source = None;
    let mut price_time = None;
    let mut balances = Vec::new();
    let security = instrument(fin)?;
    for field in &fin.fields {
        let tag = field.tag.as_str();
        if tag == "35B" {
            continue;
        }
        let (qualifier, value) = qualified(&field.value)?;
        match (tag, qualifier) {
            ("90A" | "90B", "MRKT" | "INDC") => {
                let quoted = match (tag, value.split_once('/')) {
                    ("90A", Some(("PRCT", raw))) => PriceValue::Percent(decimal(raw)?),
                    ("90B", Some(("ACTU", raw))) => {
                        let m = money(raw)?;
                        if m.negative {
                            return Err(ParseError::Invalid("negative MT536 price"));
                        }
                        PriceValue::Actual(Amount {
                            currency: m.currency,
                            value: m.value,
                        })
                    }
                    _ => return Err(ParseError::Invalid("MT536 price")),
                };
                assign(
                    &mut price,
                    Price {
                        indicative: qualifier == "INDC",
                        value: quoted,
                    },
                )?;
            }
            ("94B", "PRIC") => {
                let (kind, text) = value
                    .split_once('/')
                    .map_or((value, None), |(k, t)| (k, Some(t)));
                if !matches!(kind, "LMAR" | "THEO" | "VEND")
                    || text
                        .is_some_and(|t| t.is_empty() || t.contains('\n') || t.chars().count() > 30)
                {
                    return Err(ParseError::Invalid("MT536 price source"));
                }
                assign(&mut price_source, value.to_owned())?;
            }
            ("98A" | "98C", "PRIC") => assign(&mut price_time, timestamp(value, tag == "98C")?)?,
            ("93B", stage) => {
                let stage = match stage {
                    "FIOP" => BalanceStage::Opening,
                    "INOP" => BalanceStage::InterimOpening,
                    "FICL" => BalanceStage::Closing,
                    "INCL" => BalanceStage::InterimClosing,
                    _ => return Err(ParseError::Invalid("MT536 balance qualifier")),
                };
                let (negative, quantity) = quantity(value, true)?;
                balances.push(Balance {
                    stage,
                    negative,
                    quantity,
                });
            }
            _ => return Err(ParseError::Invalid("unsupported MT536 instrument field")),
        }
    }
    let [tran] = fin.children.as_slice() else {
        return Err(ParseError::Invalid("expected one MT536 TRAN per FIN"));
    };
    if tran.name != "TRAN" {
        return Err(ParseError::Invalid("expected MT536 TRAN"));
    }
    Ok(Transaction {
        instrument: security,
        price,
        price_source,
        price_time,
        balances,
        details: booking(tran)?,
    })
}

#[cfg(test)]
mod tests {
    use super::{super::parse_mt536, Activity, BalanceStage, Direction, PriceValue, Quantity};

    /// Synthetic bookings for the shares and reserve notes in custody.
    const FIXTURE: &str = include_str!("fixtures/transactions.mt536");

    /// Reads each instrument and both legs of its booking independently.
    #[test]
    fn distinguishes_securities_cash_and_settlement_dates() {
        let page = parse_mt536(FIXTURE.as_bytes()).expect("MT536 page");
        let [equity, bond] = page.records.as_slice() else {
            panic!("expected two bookings")
        };
        assert_eq!(equity.instrument.isin.as_deref(), Some("DE000TST8101"));
        assert_eq!(equity.price_source.as_deref(), Some("VEND/Lantern desk"));
        assert!(
            matches!(equity.price.as_ref().map(|p| &p.value), Some(PriceValue::Actual(a)) if a.value.to_string() == "12,5")
        );
        assert_eq!(equity.balances[1].stage, BalanceStage::Closing);
        assert_eq!(
            equity.balances[1].quantity,
            Quantity::Units("48,".parse().expect("decimal"))
        );
        let receipt = equity.details.as_ref().expect("receipt");
        assert_eq!(receipt.direction, Direction::Receipt);
        assert_eq!(receipt.activity, Activity::Settlement);
        assert_eq!(receipt.effective.date.to_string(), "2024-02-12");
        assert_eq!(
            receipt
                .value_date
                .as_ref()
                .expect("value date")
                .date
                .to_string(),
            "2024-02-14"
        );
        let debit = receipt.posted.as_ref().expect("cash debit");
        assert!(debit.negative);
        assert_eq!(debit.currency.as_str(), "EUR");
        assert_eq!(debit.value.to_string(), "100,");
        assert_eq!(bond.instrument.wkn.as_deref(), Some("TST924"));
        let delivery = bond.details.as_ref().expect("delivery");
        assert_eq!(
            delivery.quantity,
            Quantity::FaceAmount("1000,".parse().expect("decimal"))
        );
        assert_eq!(delivery.direction, Direction::Delivery);
        assert_eq!(delivery.accrued_days, Some(6));
        let interest = delivery
            .accrued_interest
            .as_ref()
            .expect("accrued interest");
        assert!(!interest.negative);
        assert_eq!(interest.currency.as_str(), "CAD");
        assert_eq!(interest.value.to_string(), "1,25");
        assert_eq!(
            delivery
                .effective
                .time
                .expect("settlement time")
                .to_string(),
            "14:05:09"
        );
        assert!(delivery.reversal);
        assert_eq!(
            delivery.narrative.as_deref(),
            Some("Return excess notes\nKiln reserve allocation")
        );
    }

    /// A link without a detail sequence still describes a movement.
    #[test]
    fn retains_movements_without_booking_details() {
        let (before, details) = FIXTURE
            .split_once(":16R:TRANSDET\n")
            .expect("first detail sequence");
        let (_, after) = details
            .split_once(":16S:TRANSDET\n")
            .expect("first detail end");
        let page = parse_mt536(format!("{before}{after}").as_bytes()).expect("optional details");
        assert!(page.records[0].details.is_none());
        assert!(page.records[1].details.is_some());
    }

    /// Rejects inconsistent booking fields rather than guessing their meaning.
    #[test]
    fn rejects_incomplete_or_ambiguous_movements() {
        for (old, new) in [
            (":22H::REDE//RECE\n", ""),
            (
                ":19A::PSTA//NEUR100,",
                ":19A::PSTA//NEUR100,\n:19A::PSTA//EUR0,",
            ),
            ("UNIT/8,", "UNIT/N8,"),
            ("20240221140509", "20240221240509"),
            (":16R:LINK\n:20C::RELA//NONREF\n:16S:LINK\n", ""),
        ] {
            assert!(
                parse_mt536(FIXTURE.replacen(old, new, 1).as_bytes()).is_err(),
                "accepted change to {old}"
            );
        }
    }
}
