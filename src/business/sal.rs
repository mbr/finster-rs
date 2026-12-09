//! Balance enquiries, reports and bank parameters (Messages C.2.1.2).
//!
//! This codec checks segment-local constraints. Account entitlements, the
//! previous continuation token, card account status and negotiated options
//! require dialog context and are not inferred from product names.

mod payload;

use ::serde::{Deserialize, Serialize};
use jiff::civil::{Date, Time};

use crate::{
    business::Error,
    field::{Amount, BankId, Bic, CurrencyCode, Iban, NationalAccount, job::JobParameters},
    segments::SegmentPayload,
    wire::writer::WireText,
};

/// An account's international identifiers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct International {
    /// International bank account number.
    pub iban: Iban,
    /// Institution identifier.
    pub bic: Bic,
}

/// Identifiers of a single account (`ktv` or `kti`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Account {
    /// National details only, including in an international layout.
    National(NationalAccount),
    /// International details only.
    International(International),
    /// Both sets of identifiers in a single group.
    Both {
        /// International identifiers.
        international: International,
        /// Domestic identifiers.
        national: NationalAccount,
    },
}

/// Local date and optional time (`tsp`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Timestamp {
    /// Calendar date.
    pub date: Date,
    /// Sender's local time to whole seconds.
    pub time: Option<Time>,
}

/// Balance orientation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    /// Amount owed to the customer.
    Credit,
    /// Amount owed by the customer.
    Debit,
}

/// A balance at a particular local date or time (`sdo`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Balance {
    /// Debit or credit indicator.
    pub side: Side,
    /// Balance magnitude.
    pub amount: Amount,
    /// Time of the balance report.
    pub as_of: Timestamp,
}

/// Balance information for one account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    /// Institution's product name.
    pub product: String,
    /// Account currency, shared by every reported amount.
    pub currency: CurrencyCode,
    /// Posted balance.
    pub booked: Balance,
    /// Balance of pending transactions.
    pub pending: Option<Balance>,
    /// Credit line.
    pub credit_line: Option<Amount>,
    /// Funds available for use.
    pub available: Option<Amount>,
    /// Amount already used.
    pub used: Option<Amount>,
    /// Overdraft beyond the available credit.
    pub overdraft: Option<Amount>,
    /// Posting timestamp, independent of the report timestamp.
    pub posted: Option<Timestamp>,
    /// Due date for card accounts.
    pub due: Option<Date>,
}

/// Unescaped, positional text fields of one group.
struct Group(Vec<String>);

impl Group {
    /// Reads an optional bounded alphanumeric element.
    fn opt(&self, i: usize, max: usize) -> Result<Option<&str>, Error> {
        let value = self.0.get(i).map(String::as_str).filter(|s| !s.is_empty());
        if value.is_some_and(|s| s.chars().count() > max) {
            return Err(Error::Invalid("SAL element length"));
        }
        Ok(value)
    }
    /// Reads a required alphanumeric element.
    fn req(&self, i: usize, max: usize) -> Result<&str, Error> {
        self.opt(i, max)?.ok_or(Error::Invalid("missing SAL field"))
    }
    /// Parses domestic account positions at their layout-specific offset.
    fn national(&self, i: usize) -> Result<NationalAccount, Error> {
        let bank = BankId {
            country: self.req(i + 2, 3)?.parse()?,
            code: self.opt(i + 3, 30)?.map(str::to_owned),
        };
        super::institution::validate(&bank)?;
        Ok(NationalAccount {
            number: self.req(i, 30)?.to_owned(),
            subaccount: self.opt(i + 1, 30)?.map(str::to_owned),
            bank,
        })
    }

    /// Reads international and domestic identifiers independently.
    fn kti(&self) -> Result<Account, Error> {
        let international = if self.opt(0, 34)?.is_some() || self.opt(1, 11)?.is_some() {
            Some(International {
                iban: self.req(0, 34)?.parse()?,
                bic: self.req(1, 11)?.parse()?,
            })
        } else {
            None
        };
        let national = self
            .0
            .iter()
            .skip(2)
            .any(|s| !s.is_empty())
            .then(|| self.national(2))
            .transpose()?;
        Account::from_parts(international, national)
    }
    /// Reads a canonical FinTS decimal magnitude and the account currency.
    fn amount(&self, i: usize, currency: CurrencyCode) -> Result<Amount, Error> {
        let value = self.req(i, 15)?.parse()?;
        if self.req(i + 1, 3)? != currency.as_str() {
            return Err(Error::Invalid("SAL currency mismatch"));
        }
        Ok(Amount { value, currency })
    }
    /// Reads a local date and optional whole-second time.
    fn stamp(&self, i: usize) -> Result<Timestamp, Error> {
        let date = date(self.req(i, 8)?)?;
        let time = self
            .opt(i + 1, 6)?
            .map(|s| {
                if s.len() != 6 || !digits(s) || &s[4..] > "59" {
                    return Err(Error::Invalid("SAL time"));
                }
                Time::strptime("%H%M%S", s).map_err(|_| Error::Invalid("SAL time"))
            })
            .transpose()?;
        Ok(Timestamp { date, time })
    }
    /// Reads a signed balance with timestamp.
    fn balance(&self, currency: CurrencyCode) -> Result<Balance, Error> {
        let side = match self.req(0, 1)? {
            "C" => Side::Credit,
            "D" => Side::Debit,
            _ => return Err(Error::Invalid("SAL balance side")),
        };
        Ok(Balance {
            side,
            amount: self.amount(1, currency)?,
            as_of: self.stamp(3)?,
        })
    }
}

impl Account {
    /// Requires at least one complete identifier group.
    pub(super) fn from_parts(
        i: Option<International>,
        n: Option<NationalAccount>,
    ) -> Result<Self, Error> {
        match (i, n) {
            (None, Some(n)) => Ok(Self::National(n)),
            (Some(i), None) => Ok(Self::International(i)),
            (Some(international), Some(national)) => Ok(Self::Both {
                international,
                national,
            }),
            (None, None) => Err(Error::Invalid("empty account")),
        }
    }

    /// Borrows domestic identifiers, when supplied.
    pub fn national(&self) -> Option<&NationalAccount> {
        match self {
            Self::National(n) | Self::Both { national: n, .. } => Some(n),
            _ => None,
        }
    }

    /// Borrows international identifiers, when supplied.
    pub fn international(&self) -> Option<&International> {
        match self {
            Self::International(i)
            | Self::Both {
                international: i, ..
            } => Some(i),
            _ => None,
        }
    }

    /// Writes KTI positions without shortening its nested institution identifier.
    pub(super) fn kti_fields(&self) -> Vec<String> {
        let mut parts = self
            .international()
            .map(|i| [i.iban.to_string(), i.bic.to_string()])
            .unwrap_or_default()
            .to_vec();
        if let Some(n) = self.national() {
            parts.extend(national_fields(n));
        }
        parts
    }
}

/// Checks all bytes of an ASCII digit sequence.
fn digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

/// Reads a fixed-width civil date.
fn date(s: &str) -> Result<Date, Error> {
    if s.len() != 8 || !digits(s) {
        return Err(Error::Invalid("SAL date"));
    }
    Date::strptime("%Y%m%d", s).map_err(|_| Error::Invalid("SAL date"))
}
/// Encodes an unsigned calendar date.
fn date_field(date: Date) -> Result<String, Error> {
    if date.year() < 0 {
        return Err(Error::Invalid("SAL date"));
    }
    Ok(date.strftime("%Y%m%d").to_string())
}
/// Writes a local stamp to adjacent fields.
fn stamp_fields(stamp: &Timestamp) -> Result<[String; 2], Error> {
    if stamp.time.is_some_and(|t| t.subsec_nanosecond() != 0) {
        return Err(Error::Invalid("SAL time"));
    }
    Ok([
        date_field(stamp.date)?,
        stamp
            .time
            .map(|t| t.strftime("%H%M%S").to_string())
            .unwrap_or_default(),
    ])
}
/// Writes the domestic fields shared by `ktv` and `kti`.
fn national_fields(n: &NationalAccount) -> [String; 4] {
    [
        n.number.clone(),
        n.subaccount.clone().unwrap_or_default(),
        n.bank.country.to_string(),
        n.bank.code.clone().unwrap_or_default(),
    ]
}

/// Checks that a supplied text value survives canonical wire shortening.
fn validate_text(s: &str, max: usize) -> Result<(), Error> {
    if s.is_empty()
        || s.trim_matches(' ') != s
        || s.chars().count() > max
        || WireText::an(s).is_err()
    {
        return Err(Error::Invalid("SAL text"));
    }
    Ok(())
}
/// Checks the widths, repertoire and country-specific institution profile.
fn validate_national(n: &NationalAccount) -> Result<(), Error> {
    validate_text(&n.number, 30)?;
    if let Some(s) = &n.subaccount {
        validate_text(s, 30)?;
    }
    if let Some(s) = &n.bank.code {
        validate_text(s, 30)?;
    }
    super::institution::validate(&n.bank)
}

/// Defines an enquiry with its layout-specific account group.
macro_rules! enquiry {
    ($name:ident,$v:literal,$account:ty) => {
        /// Requests balance information for the given account or all accounts.
        #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub struct $name {
            /// Identifiers of the customer account.
            #[serde(with = "payload::account")]
            pub account: $account,
            /// Requests balances for all accounts.
            pub all_accounts: bool,
            /// Maximum entries per reply.
            #[serde(with = "payload::limit")]
            pub max_entries: Option<u16>,
            /// Bank's continuation token.
            #[serde(with = "payload::token")]
            pub continuation: Option<String>,
        }
        impl SegmentPayload for $name {
            const TYPE: &'static str = "HKSAL";
            const VERSION: u16 = $v;
        }
    };
}
enquiry!(Hksal6, 6, NationalAccount);
enquiry!(Hksal7, 7, Account);
enquiry!(Hksal8, 8, Account);

impl Report {
    /// An overdraft can be reported only with zero available funds.
    fn check_overdraft(&self) -> Result<(), Error> {
        if self.overdraft.is_some()
            && !self
                .available
                .as_ref()
                .is_some_and(|a| a.value.coefficient() == 0)
        {
            return Err(Error::Invalid("SAL overdraft with available funds"));
        }
        Ok(())
    }

    /// Checks the product name and cross-group amount constraints.
    fn validate(&self, attachable: Option<&Amount>) -> Result<(), Error> {
        validate_text(&self.product, 30)?;
        self.check_overdraft()?;
        for a in [
            Some(&self.booked.amount),
            self.pending.as_ref().map(|b| &b.amount),
            self.credit_line.as_ref(),
            self.available.as_ref(),
            self.used.as_ref(),
            self.overdraft.as_ref(),
            attachable,
        ]
        .into_iter()
        .flatten()
        {
            if a.currency != self.currency {
                return Err(Error::Invalid("SAL currency mismatch"));
            }
        }
        Ok(())
    }
}

/// Defines a report with only the fields supported by its layout.
macro_rules! report {
    ($name:ident, $v:literal, $account:ty $(, $attachable:ident)?) => {
        /// Reports balances for a single account.
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name {
            /// Reported account.
            pub account: $account,
            /// Amounts, product and reporting timestamps.
            pub report: Report,
            $(
                /// Amount subject to attachment at month change.
                pub $attachable: Option<Amount>,
            )?
        }

        impl SegmentPayload for $name {
            const TYPE: &'static str = "HISAL";
            const VERSION: u16 = $v;
        }
    };
}
report!(Hisal6, 6, NationalAccount);
report!(Hisal7, 7, Account);
report!(Hisal8, 8, Account, attachable);

/// Defines bank parameters with their layout-specific permission fields.
macro_rules! parameters {
    ($name:ident, $v:literal, $serde:meta $(, $allowed:ident)?) => {
        /// Describes the bank's balance enquiry parameters.
        #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
        #[$serde]
        pub struct $name {
            /// Per-job bank parameters.
            pub job: JobParameters,
            $(
                /// Whether an entry count may be specified.
                pub $allowed: bool,
            )?
        }

        impl SegmentPayload for $name {
            const TYPE: &'static str = "HISALS";
            const VERSION: u16 = $v;
        }
    };
}
parameters!(Hisals6, 6, serde(transparent));
parameters!(Hisals7, 7, serde(transparent));
parameters!(
    Hisals8,
    8,
    serde(
        into = "payload::Parameters",
        try_from = "payload::Parameters"
    ),
    entry_count_allowed
);
