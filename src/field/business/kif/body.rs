//! Positional Serde layout of an account report. Each adapter consumes one DEG;
//! repetitions and version-specific shortening belong to the enclosing report.

use std::str::FromStr;

use jiff::civil::Date;

use super::{
    Contract, MixedRates, RateSchedules, ScalarRates, amount,
    contact::{Address, AuthorizedPerson},
    date,
    details::{Fee, Loan, Savings, TermDeposit, Withdrawal},
    interest::{BonusInterestList, DebitInterestList, OverdraftList, OverdraftV5},
    number, scalar, text, timestamp,
};
use crate::{
    field::{
        Amount, Decimal,
        business::{
            Error,
            sal::{Account, Timestamp},
        },
    },
    serde::value::{Body, Element, Group},
};

/// Maps one present group to domain data, independently of its position.
struct Codec<T> {
    /// Interprets dictionary fields after framing has been removed.
    parse: fn(&[String]) -> Result<T, Error>,
    /// Produces canonical component strings, including interior placeholders.
    emit: fn(&T) -> Vec<String>,
}

/// Provides a dictionary codec for a group used at multiple positions.
pub(super) trait Components: Sized {
    /// Reads one group.
    fn parse(parts: &[String]) -> Result<Self, Error>;
    /// Writes one group.
    fn emit(&self) -> Vec<String>;
}

/// Reuses component-level dictionary rules without invoking a payload codec.
macro_rules! components {
    ($($ty:ty),+ $(,)?) => {$(impl Components for $ty {
        fn parse(parts: &[String]) -> Result<Self, Error> { Self::decode(parts) }
        fn emit(&self) -> Vec<String> { self.encode() }
    })+};
}
components!(
    Address,
    AuthorizedPerson,
    Fee,
    Loan,
    Savings<()>,
    Savings<Withdrawal>,
    TermDeposit,
    BonusInterestList,
    DebitInterestList,
    OverdraftList,
    OverdraftV5
);

/// Selects a nested dictionary group.
fn nested<T: Components>() -> Codec<T> {
    Codec {
        parse: T::parse,
        emit: T::emit,
    }
}

/// Selects a scalar with a dictionary-defined string representation.
fn code<T: ToString + FromStr>() -> Codec<T>
where
    Error: From<T::Err>,
{
    Codec {
        parse: |p| Ok(scalar(p)?.parse()?),
        emit: |v| vec![v.to_string()],
    }
}

/// Selects bounded single-line or multiline text.
fn bounded<const N: usize, const MULTILINE: bool>() -> Codec<String> {
    Codec {
        parse: |p| text(p, N, MULTILINE),
        emit: |v| vec![v.clone()],
    }
}

/// Selects the version's free-text bound.
fn information(version: u16) -> Codec<String> {
    if version <= 5 {
        bounded::<2048, true>()
    } else {
        bounded::<65536, true>()
    }
}

/// International and/or domestic account identification.
const ACCOUNT: Codec<Account> = Codec {
    parse: Account::decode,
    emit: Account::kti_fields,
};
/// Numeric account classification.
const CLASS: Codec<u8> = Codec {
    parse: |p| number(p, 1, 99),
    emit: |v| vec![v.to_string()],
};
/// Calendar date without separators.
const DATE: Codec<Date> = Codec {
    parse: |p| date(scalar(p)?),
    emit: |d| vec![d.strftime("%Y%m%d").to_string()],
};
/// Date with optional time.
const TIMESTAMP: Codec<Timestamp> = Codec {
    parse: timestamp,
    emit: |t| {
        let mut p = (DATE.emit)(&t.date);
        p.extend(t.time.map(|v| v.strftime("%H%M%S").to_string()));
        p
    },
};
/// Monetary value and currency.
const AMOUNT: Codec<Amount> = Codec {
    parse: amount,
    emit: |v| vec![v.value.to_string(), v.currency.to_string()],
};

/// Consumes positional groups, preserving omitted slots and rejecting binary.
pub(super) struct Input(std::vec::IntoIter<Group>);

impl Input {
    /// Consumes an optional position (including implicit trailing omission).
    fn take<T>(&mut self, codec: Codec<T>) -> Result<Option<T>, Error> {
        let Some(Group(parts)) = self.0.next() else {
            return Ok(None);
        };
        if parts.is_empty() {
            return Ok(None);
        }
        let strings = parts
            .into_iter()
            .map(|e| match e {
                Element::Text(s) => Ok(s),
                Element::Omitted => Ok(String::new()),
                Element::Binary(_) => Err(Error::Invalid("binary KIF field")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        (codec.parse)(&strings).map(Some)
    }
    /// Requires a populated field at the current position.
    fn required<T>(&mut self, codec: Codec<T>) -> Result<T, Error> {
        self.take(codec)?.ok_or(Error::Invalid("missing KIF field"))
    }
}

/// Collects checked groups before shortening the optional report suffix.
#[derive(Default)]
pub(super) struct Output(Vec<Group>);

impl Output {
    /// Checks that a populated dictionary group can represent its typed value.
    fn put<T: PartialEq>(&mut self, value: Option<&T>, codec: Codec<T>) -> Result<(), Error> {
        let parts = if let Some(value) = value {
            let strings = (codec.emit)(value);
            if strings.is_empty() || &(codec.parse)(&strings)? != value {
                return Err(Error::Invalid("unrepresentable KIF group"));
            }
            strings
                .into_iter()
                .map(|s| {
                    if s.is_empty() {
                        Element::Omitted
                    } else {
                        Element::Text(s)
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        self.0.push(Group(parts));
        Ok(())
    }
}

/// Ordered rate groups between the account opening date and reference account.
pub(super) trait Rates: Sized {
    /// Reads this version's consecutive rate positions.
    fn take(input: &mut Input) -> Result<Self, Error>;
    /// Writes this version's consecutive rate positions.
    fn put(&self, out: &mut Output) -> Result<(), Error>;
}

/// Defines the ordered rate slots for one contract layout.
macro_rules! rates {
    ($ty:ty, $($field:ident: $codec:expr),+) => {
        impl Rates for $ty {
            fn take(input: &mut Input) -> Result<Self, Error> {
                Ok(Self { $($field: input.take($codec)?,)+ })
            }
            fn put(&self, out: &mut Output) -> Result<(), Error> {
                $(out.put(self.$field.as_ref(), $codec)?;)+ Ok(())
            }
        }
    };
}
rates!(ScalarRates, debit: code::<Decimal>(), credit: code(), overdraft: code(), limit: AMOUNT);
rates!(MixedRates, overdraft: nested(), credit: code(), debit: nested());
rates!(RateSchedules, overdraft: nested(), credit: nested(), debit: nested());

/// Checks that product details are permitted for the reported account class.
fn check_class<R, S>(c: &Contract<R, S>, version: u16) -> Result<(), Error> {
    let class = c.account_type;
    if c.savings.is_some() && !(10..=19).contains(&class)
        || c.term_deposit.is_some() && !(20..=29).contains(&class)
        || c.loan.is_some() && !(40..=if version == 4 { 99 } else { 49 }).contains(&class)
    {
        return Err(Error::Invalid("KIF account-specific group"));
    }
    Ok(())
}

/// Decodes the selected report layout without consulting segment framing.
pub(super) fn decode<R: Rates, S: Components>(
    body: Body,
    version: u16,
) -> Result<(Contract<R, S>, Vec<Fee>), Error> {
    let mut input = Input(body.0.into_iter());
    let c = Contract {
        account: input.required(ACCOUNT)?,
        account_type: input.required(CLASS)?,
        holder: input.required(bounded::<35, false>())?,
        holder_line_2: input.take(bounded::<35, false>())?,
        product: input.take(bounded::<30, false>())?,
        currency: input.take(code())?,
        opened: input.take(DATE)?,
        rates: R::take(&mut input)?,
        reference_account: input.take(ACCOUNT)?,
        address: input.take(nested())?,
        delivery: input.take(code())?,
        frequency: input.take(code())?,
        information: input.take(information(version))?,
        signatories: {
            if version == 4 && input.0.len() < 9 {
                return Err(Error::Invalid("missing KIF v4 signatory slots"));
            }
            let mut slots = std::array::from_fn(|_| None);
            for slot in &mut slots {
                *slot = input.take(nested())?;
            }
            slots
        },
        purpose: input.take(bounded::<30, false>())?,
        as_of: input.take(TIMESTAMP)?,
        savings: input.take(nested())?,
        term_deposit: input.take(nested())?,
        loan: input.take(nested())?,
    };
    check_class(&c, version)?;
    let mut fees = Vec::new();
    if version == 7 {
        while let Some(fee) = input.take(nested())? {
            fees.push(fee);
        }
        if input.0.any(|g| !g.0.is_empty()) {
            return Err(Error::Invalid("KIF fee after padding"));
        }
    } else if input.0.len() != 0 {
        return Err(Error::Invalid("excess KIF groups"));
    }
    Ok((c, fees))
}

/// Encodes checked contract positions with version-specific terminal shortening.
pub(super) fn encode<R: Rates, S: Components + PartialEq>(
    c: &Contract<R, S>,
    version: u16,
    fees: &[Fee],
) -> Result<Body, Error> {
    check_class(c, version)?;
    let mut out = Output::default();
    out.put(Some(&c.account), ACCOUNT)?;
    out.put(Some(&c.account_type), CLASS)?;
    out.put(Some(&c.holder), bounded::<35, false>())?;
    out.put(c.holder_line_2.as_ref(), bounded::<35, false>())?;
    out.put(c.product.as_ref(), bounded::<30, false>())?;
    out.put(c.currency.as_ref(), code())?;
    out.put(c.opened.as_ref(), DATE)?;
    c.rates.put(&mut out)?;
    out.put(c.reference_account.as_ref(), ACCOUNT)?;
    out.put(c.address.as_ref(), nested())?;
    out.put(c.delivery.as_ref(), code())?;
    out.put(c.frequency.as_ref(), code())?;
    out.put(c.information.as_ref(), information(version))?;
    for signer in &c.signatories {
        out.put(signer.as_ref(), nested())?;
    }
    let minimum = if version == 4 { out.0.len() } else { 3 };
    out.put(c.purpose.as_ref(), bounded::<30, false>())?;
    out.put(c.as_of.as_ref(), TIMESTAMP)?;
    out.put(c.savings.as_ref(), nested())?;
    out.put(c.term_deposit.as_ref(), nested())?;
    out.put(c.loan.as_ref(), nested())?;
    for fee in fees {
        out.put(Some(fee), nested())?;
    }
    while out.0.len() > minimum && out.0.last().is_some_and(|g| g.0.is_empty()) {
        out.0.pop();
    }
    Ok(Body(out.0))
}
