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
        Error, reject_binary,
        sal::{Account, Timestamp},
    },
    field::{Amount, CurrencyCode, Decimal},
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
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
impl ScalarRates {
    /// Reads the rate block.
    fn read(c: &mut Cursor<'_>) -> Result<Self, Error> {
        Ok(Self {
            debit: c.optional(rate)?,
            credit: c.optional(rate)?,
            overdraft: c.optional(rate)?,
            limit: c.optional(amount)?,
        })
    }
    /// Writes the rate block.
    fn write(&self, g: &mut Vec<Vec<String>>) {
        g.extend([
            field(self.debit),
            field(self.credit),
            field(self.overdraft),
            self.limit
                .as_ref()
                .map(|a| vec![a.value.to_string(), a.currency.to_string()])
                .unwrap_or_default(),
        ]);
    }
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
impl MixedRates {
    /// Reads the rate block.
    fn read(c: &mut Cursor<'_>) -> Result<Self, Error> {
        Ok(Self {
            overdraft: c.optional(interest::OverdraftV5::decode)?,
            credit: c.optional(rate)?,
            debit: c.optional(interest::DebitInterestList::decode)?,
        })
    }
    /// Writes the rate block.
    fn write(&self, g: &mut Vec<Vec<String>>) {
        g.extend([
            self.overdraft
                .as_ref()
                .map(interest::OverdraftV5::encode)
                .unwrap_or_default(),
            field(self.credit),
            self.debit
                .as_ref()
                .map(interest::DebitInterestList::encode)
                .unwrap_or_default(),
        ]);
    }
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
impl RateSchedules {
    /// Reads the rate block.
    fn read(c: &mut Cursor<'_>) -> Result<Self, Error> {
        Ok(Self {
            overdraft: c.optional(interest::OverdraftList::decode)?,
            credit: c.optional(interest::BonusInterestList::decode)?,
            debit: c.optional(interest::DebitInterestList::decode)?,
        })
    }
    /// Writes the rate block.
    fn write(&self, g: &mut Vec<Vec<String>>) {
        g.extend([
            self.overdraft
                .as_ref()
                .map(interest::OverdraftList::encode)
                .unwrap_or_default(),
            self.credit
                .as_ref()
                .map(interest::BonusInterestList::encode)
                .unwrap_or_default(),
            self.debit
                .as_ref()
                .map(interest::DebitInterestList::encode)
                .unwrap_or_default(),
        ]);
    }
}
/// Reads a scalar interest rate.
fn rate(p: &[String]) -> Result<Decimal, Error> {
    Ok(scalar(p)?.parse()?)
}
/// Consumes positional fields, allowing omission only for optional groups.
struct Cursor<'a> {
    /// Remaining groups, without the header.
    groups: &'a [Vec<String>],
}

impl Cursor<'_> {
    /// Takes the next group without inventing significant values at the end.
    fn next(&mut self) -> &[String] {
        if let Some((head, tail)) = self.groups.split_first() {
            self.groups = tail;
            head
        } else {
            &[]
        }
    }
    /// Takes a nonempty optional group.
    fn optional<T>(
        &mut self,
        f: impl FnOnce(&[String]) -> Result<T, Error>,
    ) -> Result<Option<T>, Error> {
        let fields = self.next();
        if fields.is_empty() {
            Ok(None)
        } else {
            f(fields).map(Some)
        }
    }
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

/// Emits a scalar group or an omitted position.
fn field<T: ToString>(v: Option<T>) -> Vec<String> {
    v.into_iter().map(|x| x.to_string()).collect()
}

/// Reads the terminal fee list.
fn read_fees(groups: &[Vec<String>]) -> Result<Vec<Fee>, Error> {
    let mut fees = Vec::new();
    let mut fee_padding = false;
    for group in groups {
        if group.is_empty() {
            fee_padding = true;
        } else if fee_padding {
            return Err(Error::Invalid("KIF fee after terminal padding"));
        } else {
            fees.push(Fee::decode(group)?);
        }
    }
    Ok(fees)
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
impl<R, S> Contract<R, S> {
    /// Reads the contract, leaving any terminal fee groups in the cursor.
    fn read(
        version: u16,
        c: &mut Cursor<'_>,
        rates: impl FnOnce(&mut Cursor<'_>) -> Result<R, Error>,
        savings: impl FnOnce(&[String]) -> Result<S, Error>,
    ) -> Result<Self, Error> {
        let account = Account::decode(c.next())?;
        let account_type = number(c.next(), 1, 99)?;
        let holder = text(c.next(), 35, false)?;
        let holder_line_2 = c.optional(|p| text(p, 35, false))?;
        let product = c.optional(|p| text(p, 30, false))?;
        let currency = c.optional(|p| Ok(scalar(p)?.parse()?))?;
        let opened = c.optional(|p| date(scalar(p)?))?;
        let rates = rates(c)?;
        let reference_account = c.optional(Account::decode)?;
        let address = c.optional(Address::decode)?;
        let delivery = c.optional(|p| scalar(p)?.parse())?;
        let frequency = c.optional(|p| scalar(p)?.parse())?;
        let information = c.optional(|p| text(p, if version <= 5 { 2048 } else { 65536 }, true))?;
        if version == 4 && c.groups.len() < 9 {
            return Err(Error::Invalid("KIF v4 requires nine signatory slots"));
        }
        let mut signatories = std::array::from_fn(|_| None);
        for slot in &mut signatories {
            *slot = c.optional(AuthorizedPerson::decode)?;
        }
        let purpose = c.optional(|p| text(p, 30, false))?;
        let as_of = c.optional(timestamp)?;
        let savings = c.optional(savings)?;
        let term_deposit = c.optional(TermDeposit::decode)?;
        let loan = c.optional(Loan::decode)?;
        if (savings.is_some() && !(10..=19).contains(&account_type))
            || (term_deposit.is_some() && !(20..=29).contains(&account_type))
            || (loan.is_some()
                && !(40..=if version == 4 { 99 } else { 49 }).contains(&account_type))
        {
            return Err(Error::Invalid("KIF account-specific group"));
        }
        Ok(Self {
            account,
            account_type,
            holder,
            holder_line_2,
            product,
            currency,
            opened,
            rates,
            reference_account,
            address,
            delivery,
            frequency,
            information,
            signatories,
            purpose,
            as_of,
            savings,
            term_deposit,
            loan,
        })
    }
    /// Collects positional groups including any terminal fees.
    fn groups(
        &self,
        version: u16,
        rates: impl FnOnce(&R, &mut Vec<Vec<String>>),
        savings: impl FnOnce(&S) -> Vec<String>,
        fees: &[Fee],
    ) -> Vec<Vec<String>> {
        let mut groups = vec![
            self.account.kti_fields(),
            field(Some(self.account_type)),
            field(Some(&self.holder)),
            field(self.holder_line_2.as_ref()),
            field(self.product.as_ref()),
            field(self.currency.as_ref()),
            field(self.opened.map(|d| d.strftime("%Y%m%d").to_string())),
        ];
        rates(&self.rates, &mut groups);
        groups.extend([
            self.reference_account
                .as_ref()
                .map(Account::kti_fields)
                .unwrap_or_default(),
            self.address
                .as_ref()
                .map(Address::encode)
                .unwrap_or_default(),
            field(self.delivery),
            field(self.frequency),
            field(self.information.as_ref()),
        ]);
        groups.extend(
            self.signatories
                .iter()
                .map(|s| s.as_ref().map(AuthorizedPerson::encode).unwrap_or_default()),
        );
        let minimum = if version == 4 { groups.len() } else { 3 };
        groups.push(field(self.purpose.as_ref()));
        groups.push(
            self.as_of
                .as_ref()
                .map(|t| {
                    let mut p = vec![t.date.strftime("%Y%m%d").to_string()];
                    p.extend(t.time.map(|v| v.strftime("%H%M%S").to_string()));
                    p
                })
                .unwrap_or_default(),
        );
        groups.push(self.savings.as_ref().map(savings).unwrap_or_default());
        groups.push(
            self.term_deposit
                .as_ref()
                .map(TermDeposit::encode)
                .unwrap_or_default(),
        );
        groups.push(self.loan.as_ref().map(Loan::encode).unwrap_or_default());
        groups.extend(fees.iter().map(Fee::encode));
        while groups.len() > minimum && groups.last().is_some_and(Vec::is_empty) {
            groups.pop();
        }
        groups
    }
}
/// Reads Latin-1 text fields without accepting binary framing.
fn text_groups(seg: &ParsedSegment) -> Result<Vec<Vec<String>>, Error> {
    reject_binary(seg)?;
    Ok((0..)
        .map_while(|i| seg.deg(i))
        .map(|g| {
            g.0.iter()
                .map(|de| de.0.iter().copied().map(char::from).collect())
                .collect()
        })
        .collect())
}

/// Emits validated positional fields, preserving spaces and empty groups.
fn write_groups(groups: &[Vec<String>], seg: &mut SegmentWriter) -> Result<(), WriteError> {
    for parts in groups {
        let mut group = seg.deg();
        for s in parts {
            group.de(WireText::txt_untrimmed(s)?);
        }
    }
    Ok(())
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
        impl $name {
            /// Decodes the positional fields after the header.
            fn from_groups(groups: &[Vec<String>]) -> Result<Self, Error> {
                let mut c = Cursor { groups };
                let contract = Contract::read(
                    Self::VERSION, &mut c, <$rates>::read, Savings::<$extra>::decode,
                )?;
                $(let $fees = read_fees(std::mem::take(&mut c.groups))?;)?
                if !c.groups.is_empty() {
                    return Err(Error::Invalid("KIF excess groups"));
                }
                Ok(Self { contract, $($fees,)? })
            }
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
            type DecodeError = Error;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                super::check_reference::<Self>(seg)?;
                Self::from_groups(&text_groups(seg)?)
            }

            fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
                let groups = self.contract.groups(
                    Self::VERSION, <$rates>::write, Savings::<$extra>::encode,
                    report!(@fees self $(, $fees)?),
                );
                if Self::from_groups(&groups).as_ref() != Ok(self) {
                    return Err(WriteError::InvalidField("HIKIF body"));
                }
                write_groups(&groups, seg)
            }
        }
    };
    (@fees $s:ident) => { &[] };
    (@fees $s:ident, $fees:ident) => { &$s.$fees };
}
report!(Hikif4, 4, ScalarRates, ());
report!(Hikif5, 5, MixedRates, ());
report!(Hikif6, 6, RateSchedules, ());
report!(Hikif7, 7, RateSchedules, Withdrawal, fees);
