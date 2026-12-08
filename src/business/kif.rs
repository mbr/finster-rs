//! Account information reports (Messages C.2.2.3-6 and its data dictionary).
//! Formals H.1.2 fixes the width of interior optional repetitions: a name
//! in a signatory slot is never guessed to be the following account purpose.

pub mod contact;
pub mod details;
pub mod interest;

use contact::{Account, Address, AuthorizedPerson};
use details::{Fee, Loan, Savings, TermDeposit};
use jiff::civil::{Date, Time};

use crate::{
    business::{
        Error, check_header, reject_binary,
        sal::{Amount, Timestamp},
        value::Value,
    },
    wire::{
        ParsedSegment,
        writer::{MessageWriter, WireText},
    },
};

/// Verified account information layouts.
pub const LAYOUTS: &[(&str, u16)] = &[("HIKIF", 4), ("HIKIF", 5), ("HIKIF", 6), ("HIKIF", 7)];

/// Interest schedules and credit limits as specified for the report version.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Rates {
    /// Original scalar rate fields in version four.
    Scalar {
        /// Arranged debit rate.
        debit: Option<Value>,
        /// Credit interest rate.
        credit: Option<Value>,
        /// Excess overdraft rate.
        overdraft: Option<Value>,
        /// Arranged credit line.
        limit: Option<Amount>,
    },
    /// Version five retains a scalar credit rate.
    Mixed {
        /// Overdraft rate schedule.
        overdraft: Option<interest::OverdraftV5>,
        /// Credit interest rate.
        credit: Option<Value>,
        /// Debit rate schedule.
        debit: Option<interest::DebitInterestList>,
    },
    /// Separate rate schedules in versions six and seven.
    Schedules {
        /// Overdraft rates and thresholds.
        overdraft: Option<interest::OverdraftList>,
        /// Credit and bonus interest rates.
        credit: Option<interest::BonusInterestList>,
        /// Debit rates and thresholds.
        debit: Option<interest::DebitInterestList>,
    },
}

impl Rates {
    /// Consumes the version-specific block before the reference account.
    fn read(v: u16, c: &mut Cursor<'_>) -> Result<Self, Error> {
        let value = |p: &[String]| scalar(p)?.parse();
        Ok(match v {
            4 => Self::Scalar {
                debit: c.optional(value)?,
                credit: c.optional(value)?,
                overdraft: c.optional(value)?,
                limit: c.optional(amount)?,
            },
            5 => Self::Mixed {
                overdraft: c.optional(interest::OverdraftV5::decode)?,
                credit: c.optional(value)?,
                debit: c.optional(interest::DebitInterestList::decode)?,
            },
            6 | 7 => Self::Schedules {
                overdraft: c.optional(interest::OverdraftList::decode)?,
                credit: c.optional(interest::BonusInterestList::decode)?,
                debit: c.optional(interest::DebitInterestList::decode)?,
            },
            _ => return Err(Error::Unsupported),
        })
    }
    /// Appends either the scalar fields or the flattened schedules.
    fn write(&self, g: &mut Vec<Vec<String>>) {
        match self {
            Self::Scalar {
                debit,
                credit,
                overdraft,
                limit,
            } => g.extend([
                field(*debit),
                field(*credit),
                field(*overdraft),
                limit
                    .as_ref()
                    .map(|a| vec![a.value.to_string(), a.currency.clone()])
                    .unwrap_or_default(),
            ]),
            Self::Mixed {
                overdraft,
                credit,
                debit,
            } => g.extend([
                overdraft
                    .as_ref()
                    .map(interest::OverdraftV5::encode)
                    .unwrap_or_default(),
                field(*credit),
                debit
                    .as_ref()
                    .map(interest::DebitInterestList::encode)
                    .unwrap_or_default(),
            ]),
            Self::Schedules {
                overdraft,
                credit,
                debit,
            } => g.extend([
                overdraft
                    .as_ref()
                    .map(interest::OverdraftList::encode)
                    .unwrap_or_default(),
                credit
                    .as_ref()
                    .map(interest::BonusInterestList::encode)
                    .unwrap_or_default(),
                debit
                    .as_ref()
                    .map(interest::DebitInterestList::encode)
                    .unwrap_or_default(),
            ]),
        }
    }
}

/// Contract information for one account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Body {
    /// Segment layout version.
    pub version: u16,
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
    pub currency: Option<String>,
    /// Account opening date.
    pub opened: Option<Date>,
    /// Rates and credit limits in the version's layout.
    pub rates: Rates,
    /// Linked settlement account.
    pub reference_account: Option<Account>,
    /// Correspondence address.
    pub address: Option<Address>,
    /// Statement delivery code.
    pub delivery: Option<u8>,
    /// Statement frequency code.
    pub frequency: Option<u8>,
    /// Unstructured additional information (multiline).
    pub information: Option<String>,
    /// Informational signatories, preserving the nine positional slots.
    pub signatories: [Option<AuthorizedPerson>; 9],
    /// Intended use of the account.
    pub purpose: Option<String>,
    /// Effective date and optional time of the report.
    pub as_of: Option<Timestamp>,
    /// Savings account contract.
    pub savings: Option<Savings>,
    /// Fixed-term deposit contract.
    pub term_deposit: Option<TermDeposit>,
    /// Loan contract or guarantee.
    pub loan: Option<Loan>,
    /// Groups of charges (version seven).
    pub fees: Vec<Fee>,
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

/// Validates the lexical representation of a currency.
fn currency(s: &str) -> Result<String, Error> {
    if s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) {
        Ok(s.into())
    } else {
        Err(Error::Invalid("KIF currency"))
    }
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
        currency: currency(c)?,
    })
}

/// Emits a scalar group or an omitted position.
fn field<T: ToString>(v: Option<T>) -> Vec<String> {
    v.into_iter().map(|x| x.to_string()).collect()
}

impl Body {
    /// Decodes a report, validating the exact version and its account-type rules.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        if !LAYOUTS.contains(&(seg.seg_type(), seg.version())) {
            return Err(Error::Unsupported);
        }
        check_header(seg.seg_type(), seg.seg_num(), seg.reference())?;
        reject_binary(seg)?;
        let groups: Vec<Vec<String>> = (0..)
            .map_while(|i| seg.deg(i))
            .map(|g| {
                g.0.iter()
                    .map(|de| de.0.iter().copied().map(char::from).collect())
                    .collect()
            })
            .collect();
        Self::from_groups(seg.version(), &groups)
    }
    /// Parses positional body fields without trimming interior padding.
    fn from_groups(version: u16, groups: &[Vec<String>]) -> Result<Self, Error> {
        let mut c = Cursor { groups };
        let account = Account::decode(c.next())?;
        let account_type = number(c.next(), 1, 99)?;
        let holder = text(c.next(), 35, false)?;
        let holder_line_2 = c.optional(|p| text(p, 35, false))?;
        let product = c.optional(|p| text(p, 30, false))?;
        let currency = c.optional(|p| currency(scalar(p)?))?;
        let opened = c.optional(|p| date(scalar(p)?))?;
        let rates = Rates::read(version, &mut c)?;
        let reference_account = c.optional(Account::decode)?;
        let address = c.optional(Address::decode)?;
        let delivery = c.optional(|p| number(p, 0, 4))?;
        let frequency = c.optional(|p| number(p, 1, 6))?;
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
        let savings = c.optional(|p| Savings::decode(p, if version == 7 { 2 } else { 1 }))?;
        let term_deposit = c.optional(TermDeposit::decode)?;
        let loan = c.optional(Loan::decode)?;
        if (savings.is_some() && !(10..=19).contains(&account_type))
            || (term_deposit.is_some() && !(20..=29).contains(&account_type))
            || (loan.is_some()
                && !(40..=if version == 4 { 99 } else { 49 }).contains(&account_type))
        {
            return Err(Error::Invalid("KIF account-specific group"));
        }
        if version != 7 && !c.groups.is_empty() {
            return Err(Error::Invalid("KIF excess groups"));
        }
        let mut fees = Vec::new();
        let mut fee_padding = false;
        for group in c.groups {
            if group.is_empty() {
                fee_padding = true;
            } else if fee_padding {
                return Err(Error::Invalid("KIF fee after terminal padding"));
            } else {
                fees.push(Fee::decode(group)?);
            }
        }
        Ok(Self {
            version,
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
            fees,
        })
    }
    /// Encodes one complete segment after checking representability in the layout.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, Error> {
        if !LAYOUTS.contains(&("HIKIF", self.version)) {
            return Err(Error::Unsupported);
        }
        check_header("HIKIF", number, reference)?;
        let mut groups = vec![
            self.account.encode(),
            field(Some(self.account_type)),
            field(Some(&self.holder)),
            field(self.holder_line_2.as_ref()),
            field(self.product.as_ref()),
            field(self.currency.as_ref()),
            field(self.opened.map(|d| d.strftime("%Y%m%d").to_string())),
        ];
        self.rates.write(&mut groups);
        groups.extend([
            self.reference_account
                .as_ref()
                .map(Account::encode)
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
        let minimum = if self.version == 4 { groups.len() } else { 3 };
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
        groups.push(
            self.savings
                .as_ref()
                .map(|s| s.encode(if self.version == 7 { 2 } else { 1 }))
                .unwrap_or_default(),
        );
        groups.push(
            self.term_deposit
                .as_ref()
                .map(TermDeposit::encode)
                .unwrap_or_default(),
        );
        groups.push(self.loan.as_ref().map(Loan::encode).unwrap_or_default());
        groups.extend(self.fees.iter().map(Fee::encode));
        while groups.len() > minimum && groups.last().is_some_and(Vec::is_empty) {
            groups.pop();
        }
        if Self::from_groups(self.version, &groups)? != *self {
            return Err(Error::Invalid("KIF body not representable"));
        }
        let mut bytes = Vec::new();
        let mut writer = MessageWriter::new(&mut bytes);
        let mut seg = writer
            .segment_with_reference(
                "HIKIF",
                number,
                self.version,
                reference.ok_or(Error::Invalid("KIF reference"))?,
            )
            .map_err(|_| Error::Invalid("KIF header"))?;
        for parts in groups {
            let mut group = seg.deg();
            for s in &parts {
                group.de(WireText::txt_untrimmed(s).map_err(|_| Error::Invalid("KIF text"))?);
            }
        }
        drop(seg);
        Ok(bytes)
    }
}
