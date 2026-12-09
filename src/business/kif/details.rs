//! Product-specific account information from the FinTS 3.0 GV dictionary.

use jiff::civil::Date;

use super::codes::{InterestMethod, Period, Reinvestment};
use crate::{
    business::{Error, sal::Account},
    field::{Amount, Decimal},
    wire::writer::WireText,
};

/// Reads optional fields while retaining the fixed widths of nested DEGs (H.1).
struct Reader<'a>(&'a [String]);

impl<'a> Reader<'a> {
    /// Takes a nested field, rejecting shortened populated groups.
    fn take(&mut self, width: usize) -> Result<Option<&'a [String]>, Error> {
        let (head, rest) = self.0.split_at(width.min(self.0.len()));
        self.0 = rest;
        if !head.is_empty() && head.len() != width {
            return Err(Error::Invalid("short nested HIKIF group"));
        }
        if head.iter().all(String::is_empty) {
            Ok(None)
        } else {
            Ok(Some(head))
        }
    }

    /// Requires that the layout consume every supplied position.
    fn finish(self) -> Result<(), Error> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Error::Invalid("excess HIKIF fields"))
        }
    }
}

/// Defers absent positions so only entire trailing fields are shortened.
#[derive(Default)]
struct Writer {
    parts: Vec<String>,
    absent: usize,
}

impl Writer {
    /// Writes a populated field after pending placeholders.
    fn put(&mut self, parts: impl IntoIterator<Item = String>) {
        self.parts
            .resize(self.parts.len() + self.absent, String::new());
        self.absent = 0;
        self.parts.extend(parts);
    }
}

/// Describes a scalar or nested group occupying a fixed number of positions.
trait Field {
    type Data;
    const WIDTH: usize = 1;
    fn read(p: &[String]) -> Result<Self::Data, Error>;
    fn write(value: &Self::Data) -> Vec<String>;
    fn optional(r: &mut Reader<'_>) -> Result<Option<Self::Data>, Error> {
        r.take(Self::WIDTH)?.map(Self::read).transpose()
    }
    fn emit(w: &mut Writer, v: &Option<Self::Data>) {
        if let Some(v) = v {
            w.put(Self::write(v));
        } else {
            w.absent += Self::WIDTH;
        }
    }
}

/// Defines a checked scalar retaining its parsed value.
macro_rules! scalar {
    ($name:ident, $ty:ty, $parse:expr, $format:expr) => {
        struct $name;
        impl Field for $name {
            type Data = $ty;
            fn read(p: &[String]) -> Result<Self::Data, Error> {
                ($parse)(p[0].as_str())
            }
            fn write(v: &Self::Data) -> Vec<String> {
                vec![($format)(v)]
            }
        }
    };
}

scalar!(
    Day,
    Date,
    |s: &str| {
        if s.len() != 8 || !digits(s) {
            return Err(Error::Invalid("HIKIF date"));
        }
        Date::strptime("%Y%m%d", s).map_err(|_| Error::Invalid("HIKIF date"))
    },
    |d: &Date| d.strftime("%Y%m%d").to_string()
);
scalar!(
    Rate,
    Decimal,
    |s: &str| s.parse().map_err(Error::from),
    ToString::to_string
);
scalar!(
    Due,
    String,
    |s: &str| {
        if s.len() == 4 && digits(s) && Date::strptime("%Y%m%d", format!("2000{s}")).is_ok() {
            Ok(s.into())
        } else {
            Err(Error::Invalid("HIKIF MMDD"))
        }
    },
    Clone::clone
);
scalar!(
    Flag,
    bool,
    |s| match s {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(Error::Invalid("HIKIF flag")),
    },
    |b: &bool| if *b { "J".into() } else { "N".into() }
);

/// Checks the ASCII numeric repertoire.
fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Bounded, minimally represented unsigned number.
struct Num<const N: usize>;
impl<const N: usize> Field for Num<N> {
    type Data = u16;
    fn read(p: &[String]) -> Result<u16, Error> {
        let s = &p[0];
        if s.len() > N || !digits(s) || (s.len() > 1 && s.starts_with('0')) {
            return Err(Error::Invalid("HIKIF num"));
        }
        s.parse().map_err(|_| Error::Invalid("HIKIF num"))
    }
    fn write(v: &u16) -> Vec<String> {
        vec![v.to_string()]
    }
}

/// Bounded text with the GV field's repertoire.
struct Text<const N: usize, const MULTILINE: bool>;
impl<const N: usize, const M: bool> Field for Text<N, M> {
    type Data = String;
    fn read(p: &[String]) -> Result<String, Error> {
        let s = &p[0];
        if s.is_empty()
            || s.trim_matches(' ') != s
            || s.chars().count() > N
            || (if M { WireText::txt(s) } else { WireText::an(s) }).is_err()
        {
            return Err(Error::Invalid("HIKIF text"));
        }
        Ok(s.clone())
    }
    fn write(v: &String) -> Vec<String> {
        vec![v.clone()]
    }
}

scalar!(Interval, Period, str::parse, ToString::to_string);
scalar!(Method, InterestMethod, str::parse, ToString::to_string);
scalar!(Renew, Reinvestment, str::parse, ToString::to_string);

impl Field for Amount {
    type Data = Self;
    const WIDTH: usize = 2;
    fn read(p: &[String]) -> Result<Self, Error> {
        Ok(Self {
            value: p[0].parse()?,
            currency: p[1].parse()?,
        })
    }
    fn write(v: &Self) -> Vec<String> {
        vec![v.value.to_string(), v.currency.to_string()]
    }
}

impl Field for Account {
    type Data = Self;
    const WIDTH: usize = 6;
    fn read(p: &[String]) -> Result<Self, Error> {
        Self::decode(p)
    }
    fn write(v: &Self) -> Vec<String> {
        let mut p = v.kti_fields();
        p.resize(Self::WIDTH, String::new());
        p
    }
}

/// Defines a dictionary-ordered sequence of optional fields and its inverse.
macro_rules! sequence {
    ($(#[$meta:meta])* $name:ident {$($field:ident : $codec:ty => $ty:ty),+ $(,)?}) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Default, Eq, PartialEq)]
        pub struct $name {
            $(#[doc = stringify!($field)] pub $field: Option<$ty>,)+
        }

        impl $name {
            /// Reads the fields in GV dictionary order.
            fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
                Ok(Self { $($field: <$codec>::optional(r)?,)+ })
            }

            /// Emits placeholders only when followed by a populated field.
            fn emit(&self, w: &mut Writer) {
                $(<$codec>::emit(w, &self.$field);)+
            }
        }
    }
}

sequence! {
    /// Describes a fixed-term deposit or annuity savings plan.
    TermDeposit {
        principal: Amount => Amount,
        invested_on: Day => Date,
        matures_on: Day => Date,
        rate: Rate => Decimal,
        interest_method: Method => InterestMethod,
        reinvestment: Renew => Reinvestment,
        interest_period: Interval => Period,
        interest_due: Due => String,
        term_months: Num<3> => u16,
        repayment_start: Day => Date,
        repayment_period: Interval => Period,
        repayment_due: Due => String,
        repayment: Amount => Amount,
        current_value: Amount => Amount,
        maturity_credit: Amount => Amount,
        payout_account: Account => Account,
        interest_account: Account => Account,
    }
}
sequence! {
    /// Describes a credit, loan or guarantee account.
    Loan {
        approved: Amount => Amount,
        available: Amount => Amount,
        total: Amount => Amount,
        collection_account: Account => Account,
        rate: Rate => Decimal,
        fixed_rate_end: Day => Date,
        nominal_rate: Rate => Decimal,
        effective_rate: Rate => Decimal,
        repayment_rate: Rate => Decimal,
        arrears: Amount => Amount,
        instalment: Amount => Amount,
        monthly_instalment: Amount => Amount,
        agreed_repayment: Amount => Amount,
        payment_period: Interval => Period,
        payment_due: Due => String,
        repayment_period: Interval => Period,
        repayment_due: Due => String,
        interest_period: Interval => Period,
        interest_due: Due => String,
        matures_on: Day => Date,
        term_months: Num<3> => u16,
        guarantee: Amount => Amount,
        valid_from: Day => Date,
        commission: Rate => Decimal,
        limited: Flag => bool,
        limited_until: Day => Date,
        creditor_account: Account => Account,
        creditor_name: Text<35, false> => String,
    }
}

/// Rejects an empty present group; its caller handles omission.
fn present(p: &[String]) -> Result<Reader<'_>, Error> {
    if p.iter().all(String::is_empty) {
        Err(Error::Invalid("empty HIKIF group"))
    } else {
        Ok(Reader(p))
    }
}

impl TermDeposit {
    /// Reads the term deposit detail group.
    pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
        let mut r = present(parts)?;
        let v = Self::read(&mut r)?;
        r.finish()?;
        Ok(v)
    }
    /// Writes the term deposit detail group.
    pub(super) fn encode(&self) -> Vec<String> {
        let mut w = Writer::default();
        self.emit(&mut w);
        w.parts
    }
}
impl Loan {
    /// Reads loan details and checks the conditional guarantee expiry.
    pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
        let mut r = present(parts)?;
        let v = Self::read(&mut r)?;
        r.finish()?;
        if v.limited_until.is_some() != (v.limited == Some(true)) {
            return Err(Error::Invalid("HIKIF guarantee expiry"));
        }
        Ok(v)
    }
    /// Writes the loan detail group.
    pub(super) fn encode(&self) -> Vec<String> {
        let mut w = Writer::default();
        self.emit(&mut w);
        w.parts
    }
}

sequence! {
    /// Holds the savings fields common to both group versions.
    SavingsTerms {
        invested_on: Day => Date,
        matures_on: Day => Date,
        instalment: Amount => Amount,
        paid: Amount => Amount,
        payable: Amount => Amount,
        last_due: Day => Date,
        remarks: Text<2048, true> => String,
        bonus_rate: Rate => Decimal,
        notice_period: Num<2> => u16,
        lockout_period: Num<2> => u16,
    }
}
sequence! {
    /// Describes a bonus rate for an ordinal savings year.
    BonusTier { year: Num<2> => u16, rate: Rate => Decimal }
}
sequence! {
    /// Describes the rate for a deposit amount range.
    ConditionTier { rate: Rate => Decimal, from: Amount => Amount, to: Amount => Amount }
}

/// Reads consecutive populated occurrences, reserving every nonfinal slot.
fn tiers<T>(
    r: &mut Reader<'_>,
    width: usize,
    read: fn(&mut Reader<'_>) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    let mut list = Vec::new();
    let mut gap = false;
    for _ in 0..99 {
        if r.0.is_empty() {
            break;
        }
        if let Some(p) = r.take(width)? {
            if gap {
                return Err(Error::Invalid("HIKIF tier after omitted occurrence"));
            }
            list.push(read(&mut Reader(p))?);
        } else {
            gap = true;
        }
    }
    Ok(list)
}

/// Writes complete nested DEGs, including their trailing optional positions.
fn emit_tiers<T>(w: &mut Writer, list: &[T], width: usize, emit: fn(&T, &mut Writer)) {
    for t in list {
        let mut n = Writer::default();
        emit(t, &mut n);
        n.parts.resize(width, String::new());
        w.put(n.parts);
    }
}

/// Describes a savings account and its mutually exclusive rate schedules.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Savings<E> {
    /// Common deposit terms.
    pub terms: SavingsTerms,
    /// Additional terms supported by this savings layout.
    pub withdrawal: E,
    /// Annual bonus tiers.
    pub bonus: Vec<BonusTier>,
    /// Amount-based interest tiers.
    pub conditions: Vec<ConditionTier>,
}
/// Early withdrawal terms carried by the extended savings layout.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Withdrawal {
    /// Early withdrawal interest explanation.
    pub advance_interest: Option<String>,
    /// Amount exempt from early withdrawal interest.
    pub exempt: Option<Amount>,
}

/// Positional fields following the common savings terms.
trait Extension: Sized {
    /// Reads the extension without consuming the tiers that follow it.
    fn read(r: &mut Reader<'_>) -> Result<Self, Error>;
    /// Appends the extension before the first bonus tier.
    fn emit(&self, w: &mut Writer);
}

impl Extension for () {
    fn read(_: &mut Reader<'_>) -> Result<Self, Error> {
        Ok(())
    }
    fn emit(&self, _: &mut Writer) {}
}

impl Extension for Withdrawal {
    fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
        Ok(Self {
            advance_interest: Text::<99, true>::optional(r)?,
            exempt: Amount::optional(r)?,
        })
    }
    fn emit(&self, w: &mut Writer) {
        Text::<99, true>::emit(w, &self.advance_interest);
        Amount::emit(w, &self.exempt);
    }
}

/// Exposes only the two savings layouts defined in the dictionary.
macro_rules! layout {
    ($extra:ty) => {
        impl Savings<$extra> {
            /// Reads the complete savings group.
            pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
                Self::read(parts)
            }
            /// Writes the complete savings group.
            pub(super) fn encode(&self) -> Vec<String> {
                self.fields()
            }
        }
    };
}
layout!(());
layout!(Withdrawal);

impl<E> Savings<E> {
    /// Reads the savings DEG selected by the enclosing segment.
    fn read(parts: &[String]) -> Result<Self, Error>
    where
        E: Extension,
    {
        let mut r = present(parts)?;
        let terms = SavingsTerms::read(&mut r)?;
        let withdrawal = E::read(&mut r)?;
        let bonus = tiers(&mut r, 2, BonusTier::read)?;
        let conditions = tiers(&mut r, 5, ConditionTier::read)?;
        r.finish()?;
        if !bonus.is_empty() && !conditions.is_empty() {
            return Err(Error::Invalid("mixed HIKIF savings schedules"));
        }
        Ok(Self {
            terms,
            withdrawal,
            bonus,
            conditions,
        })
    }
    /// Writes the selected savings layout, leaving unrepresentable data invalid.
    fn fields(&self) -> Vec<String>
    where
        E: Extension,
    {
        if self.bonus.len() > 99
            || self.conditions.len() > 99
            || self.bonus.iter().any(|v| v == &BonusTier::default())
            || self
                .conditions
                .iter()
                .any(|v| v == &ConditionTier::default())
        {
            return Vec::new();
        }
        let mut w = Writer::default();
        self.terms.emit(&mut w);
        self.withdrawal.emit(&mut w);
        emit_tiers(&mut w, &self.bonus, 2, BonusTier::emit);
        w.absent += (99 - self.bonus.len()) * 2;
        emit_tiers(&mut w, &self.conditions, 5, ConditionTier::emit);
        w.parts
    }
}

/// Holds either the monetary charge or the event count for a fee item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Charge {
    /// Monetary charge.
    Amount(Amount),
    /// Number of events.
    Count(u16),
}
/// Describes an individual named fee in a fee group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeItem {
    /// Fee description.
    pub description: String,
    /// Amount or count, exclusively.
    pub charge: Charge,
}
/// Collects one or more fees under a group description.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fee {
    /// Fee category.
    pub category: String,
    /// Dictionary-ordered fee items.
    pub items: Vec<FeeItem>,
}
impl Fee {
    /// Reads the category followed by complete four-position fee occurrences.
    pub(super) fn decode(parts: &[String]) -> Result<Self, Error> {
        let mut r = Reader(parts);
        let category = Text::<99, true>::optional(&mut r)?
            .ok_or(Error::Invalid("missing HIKIF fee category"))?;
        let mut items = Vec::new();
        while !r.0.is_empty() {
            let p = r.take(4)?.ok_or(Error::Invalid("empty HIKIF fee"))?;
            let description = Text::<99, true>::read(p)?;
            let charge = match (p[1].is_empty(), p[2].is_empty(), p[3].is_empty()) {
                (false, false, true) => Charge::Amount(Amount::read(&p[1..3])?),
                (true, true, false) => Charge::Count(Num::<4>::read(&p[3..])?),
                _ => return Err(Error::Invalid("HIKIF fee amount or count")),
            };
            items.push(FeeItem {
                description,
                charge,
            });
        }
        if items.is_empty() {
            return Err(Error::Invalid("missing HIKIF fee"));
        }
        Ok(Self { category, items })
    }
    /// Writes all fee occurrences, including the absent alternative's slots.
    pub(super) fn encode(&self) -> Vec<String> {
        let mut p = vec![self.category.clone()];
        for item in &self.items {
            p.push(item.description.clone());
            match &item.charge {
                Charge::Amount(a) => {
                    p.extend(Amount::write(a));
                    p.push(String::new());
                }
                Charge::Count(n) => p.extend([String::new(), String::new(), n.to_string()]),
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::{Fee, Loan, Savings, TermDeposit};

    #[test]
    fn condition_schedule_follows_all_bonus_slots() {
        fn check<E: super::Extension>(prefix: usize) {
            let mut fields = vec![String::new(); prefix + 99 * 2];
            fields.extend(["2,", "100,", "EUR", "", ""].map(str::to_owned));
            let savings = Savings::<E>::read(&fields).expect("condition schedule");
            assert_eq!(savings.fields(), fields);
            fields[prefix] = "1".into();
            assert!(Savings::<E>::read(&fields).is_err());
            fields[prefix].clear();
            fields.pop();
            assert!(Savings::<E>::read(&fields).is_err());
        }
        check::<()>(13);
        check::<super::Withdrawal>(16);
    }

    #[test]
    fn fee_rows_keep_the_unused_alternative() {
        let mut fields =
            ["Costs", "Service", "3,5", "EUR", "", "Calls", "", "", "12"].map(str::to_owned);
        assert_eq!(Fee::decode(&fields).expect("fee rows").encode(), fields);
        fields[4] = "1".into();
        assert!(Fee::decode(&fields).is_err());
        assert!(Fee::decode(&fields[..4]).is_err());
    }

    #[test]
    fn checks_term_codes_and_conditional_loan_expiry() {
        let mut fields =
            ["10,", "EUR", "20240229", "", "2,", "Z", "3", "F", "0229"].map(str::to_owned);
        assert_eq!(
            TermDeposit::decode(&fields).expect("term deposit").encode(),
            fields
        );
        fields[5] = "G".into();
        assert!(TermDeposit::decode(&fields).is_err());
        let mut loan = vec![String::new(); 38];
        loan[37] = "J".into();
        assert!(Loan::decode(&loan).is_err());
        loan.push("20241231".into());
        assert_eq!(
            Loan::decode(&loan).expect("guarantee expiry").encode(),
            loan
        );
    }
}
