//! Account information reports (Messages C.2.2.3-6 and its data dictionary).
//! Formals H.1.2 fixes the width of interior optional repetitions: a name
//! in a signatory slot is never guessed to be the following account purpose.

mod body;
pub mod codes;
pub mod contact;
pub mod details;
pub mod interest;

use codes::{Delivery, Frequency};
use contact::{Address, AuthorizedPerson};
use details::{Fee, Loan, Savings, TermDeposit, Withdrawal};
use jiff::civil::{Date, Time};

use crate::{
    business::{
        Error,
        sal::{Account, Timestamp},
    },
    field::{Amount, CurrencyCode, Decimal},
    segments::SegmentPayload,
    wire::writer::WireText,
};

/// Scalar rates and arranged credit line.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScalarRates {
    /// Arranged debit rate.
    pub debit: Option<Decimal>,
    /// Credit interest rate.
    pub credit: Option<Decimal>,
    /// Excess overdraft rate.
    pub overdraft: Option<Decimal>,
    /// Arranged credit line.
    pub limit: Option<Amount>,
}

/// Rate schedules with a scalar credit rate.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MixedRates {
    /// Overdraft rate schedule.
    pub overdraft: Option<interest::OverdraftV5>,
    /// Credit interest rate.
    pub credit: Option<Decimal>,
    /// Debit rate schedule.
    pub debit: Option<interest::DebitInterestList>,
}

/// Overdraft, credit and debit schedules.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RateSchedules {
    /// Overdraft rates and thresholds.
    pub overdraft: Option<interest::OverdraftList>,
    /// Credit and bonus interest rates.
    pub credit: Option<interest::BonusInterestList>,
    /// Debit rates and thresholds.
    pub debit: Option<interest::DebitInterestList>,
}

/// Requires a nonempty scalar rather than silently dropping excess fields.
fn scalar(p: &[String]) -> Result<&str, Error> {
    match p {
        [s] if !s.is_empty() => Ok(s),
        _ => Err(Error::Invalid("KIF scalar")),
    }
}

/// Checks a bounded Latin-1 text element before exposing it as a string.
fn text(p: &[String], max: usize, multiline: bool) -> Result<String, Error> {
    let s = scalar(p)?;
    if s.trim_matches(' ') != s
        || s.chars().count() > max
        || (if multiline {
            WireText::txt(s)
        } else {
            WireText::an(s)
        })
        .is_err()
    {
        return Err(Error::Invalid("KIF text"));
    }
    Ok(s.into())
}

/// Reads a canonical numeric account class or single-digit code.
fn number(p: &[String], lo: u8, hi: u8) -> Result<u8, Error> {
    let s = scalar(p)?;
    s.parse::<u8>()
        .ok()
        .filter(|n| (lo..=hi).contains(n) && s == n.to_string())
        .ok_or(Error::Invalid("KIF code"))
}

/// Parses a calendar date with the fixed wire representation.
fn date(s: &str) -> Result<Date, Error> {
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Invalid("KIF date"));
    }
    Date::strptime("%Y%m%d", s).map_err(|_| Error::Invalid("KIF date"))
}

/// Reads the date and optional time of a timestamp (Messages B.6).
fn timestamp(p: &[String]) -> Result<Timestamp, Error> {
    let [d, rest @ ..] = p else {
        return Err(Error::Invalid("KIF timestamp"));
    };
    let time = match rest {
        [] => None,
        [s] if s.is_empty() => None,
        [s] if s.len() == 6 && s.bytes().all(|b| b.is_ascii_digit()) && &s[4..] <= "59" => {
            Some(Time::strptime("%H%M%S", s).map_err(|_| Error::Invalid("KIF time"))?)
        }
        _ => return Err(Error::Invalid("KIF timestamp")),
    };
    Ok(Timestamp {
        date: date(d)?,
        time,
    })
}

/// Reads the two mandatory components of a monetary amount.
fn amount(p: &[String]) -> Result<Amount, Error> {
    let [v, c] = p else {
        return Err(Error::Invalid("KIF amount"));
    };
    Ok(Amount {
        value: v.parse()?,
        currency: c.parse()?,
    })
}

/// Account contract with layout-specific interest and savings fields.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contract<R, S> {
    /// Account being described.
    pub account: Account,
    /// Bank-specific account class within the dictionary's numbered ranges.
    pub account_type: u8,
    /// First holder name line.
    pub holder: String,
    /// Second holder name line.
    pub holder_line_2: Option<String>,
    /// Product description.
    pub product: Option<String>,
    /// Account currency.
    pub currency: Option<CurrencyCode>,
    /// Account opening date.
    pub opened: Option<Date>,
    /// Rates and credit limits in the version's layout.
    pub rates: R,
    /// Linked settlement account.
    pub reference_account: Option<Account>,
    /// Correspondence address.
    pub address: Option<Address>,
    /// Statement delivery code.
    pub delivery: Option<Delivery>,
    /// Statement frequency code.
    pub frequency: Option<Frequency>,
    /// Unstructured additional information (multiline).
    pub information: Option<String>,
    /// Informational signatories, preserving the nine positional slots.
    pub signatories: [Option<AuthorizedPerson>; 9],
    /// Intended use of the account.
    pub purpose: Option<String>,
    /// Effective date and optional time of the report.
    pub as_of: Option<Timestamp>,
    /// Savings account contract.
    pub savings: Option<S>,
    /// Fixed-term deposit contract.
    pub term_deposit: Option<TermDeposit>,
    /// Loan contract or guarantee.
    pub loan: Option<Loan>,
}

/// Defines a report with layout-specific rates, savings and optional fees.
macro_rules! report {
    ($name:ident, $version:literal, $rates:ty, $extra:ty $(, $fees:ident)?) => {
        #[doc = concat!("Account information report, version ", stringify!($version), ".")]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Contract for the reported account.
            pub contract: Contract<$rates, Savings<$extra>>,
            $(/// Reported charges.
            pub $fees: Vec<Fee>,)?
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                body::encode(&self.contract, Self::VERSION, report!(@fees self $(, $fees)?))
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let groups = crate::serde::value::Body::deserialize(deserializer)?;
                let (contract, _charges) = body::decode(groups, Self::VERSION)
                    .map_err(::serde::de::Error::custom)?;
                Ok(Self { contract, $($fees: _charges,)? })
            }
        }
        impl SegmentPayload for $name {
            const TYPE: &'static str = "HIKIF";
            const VERSION: u16 = $version;
        }
    };
    (@fees $s:ident) => { &[] };
    (@fees $s:ident, $fees:ident) => { &$s.$fees };
}
report!(Hikif4, 4, ScalarRates, ());
report!(Hikif5, 5, MixedRates, ());
report!(Hikif6, 6, RateSchedules, ());
report!(Hikif7, 7, RateSchedules, Withdrawal, fees);
