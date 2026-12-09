//! Balance enquiries, reports and bank parameters (Messages C.2.1.2).
//!
//! This codec checks segment-local constraints. Account entitlements, the
//! previous continuation token, card account status and negotiated options
//! require dialog context and are not inferred from product names.

mod payload;

use ::serde::{Deserialize, Serialize};
use jiff::civil::{Date, Time};

use crate::{
    business::{Error, reject_binary},
    field::{Amount, BankId, Bic, CurrencyCode, Iban, NationalAccount, job::JobParameters},
    segments::SegmentPayload,
    wire::{
        ParsedSegment, RawDe, RawDeg,
        writer::{SegmentWriter, WireText, WriteError},
    },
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
    /// Reads a bounded SAL group without collapsing interior omissions.
    fn read(seg: &ParsedSegment, i: usize, max: usize) -> Result<Self, Error> {
        let fields = seg.deg(i).map_or(&[][..], |g| g.0.as_slice());
        Self::from_fields(fields, max)
    }
    /// Decodes the unescaped Latin-1 text fields of a bounded group.
    fn from_fields(fields: &[RawDe], max: usize) -> Result<Self, Error> {
        if fields.len() > max {
            return Err(Error::Invalid("SAL group width"));
        }
        let mut values = Vec::new();
        for de in fields {
            if de.0.len() > 35 {
                return Err(Error::Invalid("SAL text length"));
            }
            let s: String = de.0.iter().copied().map(char::from).collect();
            if s.trim_matches(' ') != s || WireText::an(&s).is_err() {
                return Err(Error::Invalid("SAL text"));
            }
            values.push(s);
        }
        Ok(Self(values))
    }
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
    /// Parses an optional structured field, excluding an omitted group.
    fn optional<T>(
        &self,
        parse: impl FnOnce(&Self) -> Result<T, Error>,
    ) -> Result<Option<T>, Error> {
        if self.0.is_empty() {
            Ok(None)
        } else {
            parse(self).map(Some)
        }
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

    /// Reads the international account layout shared with other enquiries.
    pub(crate) fn decode_kti(seg: &ParsedSegment, index: usize) -> Result<Self, Error> {
        let fields = Group::read(seg, index, 6)?;
        if (0..fields.0.len()).any(|i| seg.is_binary(index, i)) {
            return Err(Error::Invalid("binary account identifier"));
        }
        fields.kti()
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

    /// Writes and validates an international account group.
    pub(crate) fn encode_kti(&self) -> Result<RawDeg, Error> {
        if let Some(n) = self.national() {
            validate_national(n)?;
        }
        raw(self.kti_fields())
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
/// Parses a bounded unsigned `num` element.
fn num(s: &str, min: u16, max: u16) -> Result<u16, Error> {
    if !digits(s) || (s.len() > 1 && s.starts_with('0')) {
        return Err(Error::Invalid("SAL number"));
    }
    s.parse()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .ok_or(Error::Invalid("SAL number"))
}
/// Parses the two defined `jn` codes.
fn flag(s: &str) -> Result<bool, Error> {
    match s {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(Error::Invalid("SAL flag")),
    }
}

/// Converts positional strings to a raw group, shortening only its tail.
fn raw(fields: impl IntoIterator<Item = String>) -> Result<RawDeg, Error> {
    let mut group = Vec::new();
    for field in fields {
        if field.chars().count() > 35 {
            return Err(Error::Invalid("SAL text length"));
        }
        let bytes = field
            .chars()
            .map(|c| u8::try_from(c).map_err(|_| Error::Invalid("SAL Latin-1")))
            .collect::<Result<Vec<_>, _>>()?;
        group.push(RawDe(bytes));
    }
    while group.last().is_some_and(|de| de.0.is_empty()) {
        group.pop();
    }
    Ok(RawDeg(group))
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
/// Writes a signed balance group.
fn balance_group(b: &Balance) -> Result<RawDeg, Error> {
    raw([
        match b.side {
            Side::Credit => "C",
            Side::Debit => "D",
        }
        .into(),
        b.amount.value.to_string(),
        b.amount.currency.to_string(),
    ]
    .into_iter()
    .chain(stamp_fields(&b.as_of)?))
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
/// Writes an optional currency amount, retaining its group slot.
fn amount_group(a: Option<&Amount>) -> Result<RawDeg, Error> {
    match a {
        Some(a) => raw([a.value.to_string(), a.currency.to_string()]),
        None => Ok(RawDeg::default()),
    }
}
/// Writes a `jn` value.
fn yn(b: bool) -> String {
    if b { "J" } else { "N" }.into()
}

/// Validates text framing and the maximum group count.
fn check(seg: &ParsedSegment, width: usize) -> Result<(), Error> {
    reject_binary(seg)?;
    if seg.deg(width).is_some() {
        return Err(Error::Invalid("SAL width"));
    }
    Ok(())
}

/// Encodes and decodes the account group fixed by a segment layout.
trait AccountGroup: Sized {
    /// Reads the first group.
    fn read(seg: &ParsedSegment) -> Result<Self, Error>;
    /// Validates and stages the account fields.
    fn group(&self) -> Result<RawDeg, Error>;
}
impl AccountGroup for NationalAccount {
    fn read(seg: &ParsedSegment) -> Result<Self, Error> {
        Group::read(seg, 0, 4)?.national(0)
    }
    fn group(&self) -> Result<RawDeg, Error> {
        validate_national(self)?;
        raw(national_fields(self))
    }
}
impl AccountGroup for Account {
    fn read(seg: &ParsedSegment) -> Result<Self, Error> {
        Self::decode_kti(seg, 0)
    }
    fn group(&self) -> Result<RawDeg, Error> {
        self.encode_kti()
    }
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
/// Shortens trailing omitted groups and writes the validated text body.
fn write_groups(w: &mut SegmentWriter, groups: &[RawDeg]) -> Result<(), WriteError> {
    let end = groups
        .iter()
        .rposition(|g| !g.0.is_empty())
        .map_or(0, |i| i + 1);
    w.write_raw_body(&groups[..end])
}
/// Maps a failed SAL field validation to a writer error.
fn write_error(e: Error) -> WriteError {
    match e {
        Error::Invalid(s) => WriteError::InvalidField(s),
        _ => WriteError::InvalidField("SAL field"),
    }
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
            type DecodeError = Error;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                super::check_reference::<Self>(seg)?;
                check(seg, 4)?;
                Ok(Self {
                    account: <$account>::read(seg)?,
                    all_accounts: flag(Group::read(seg, 1, 1)?.req(0, 1)?)?,
                    max_entries: Group::read(seg, 2, 1)?
                        .opt(0, 4)?
                        .map(|s| num(s, 1, 9999))
                        .transpose()?,
                    continuation: Group::read(seg, 3, 1)?.opt(0, 35)?.map(str::to_owned),
                })
            }

            fn write(&self, w: &mut SegmentWriter) -> Result<(), WriteError> {
                if self.max_entries.is_some_and(|n| !(1..=9999).contains(&n)) {
                    return Err(WriteError::InvalidField("SAL max entries"));
                }
                if let Some(s) = &self.continuation {
                    validate_text(s, 35).map_err(write_error)?;
                }
                write_groups(
                    w,
                    &[
                        self.account.group().map_err(write_error)?,
                        raw([yn(self.all_accounts)]).map_err(write_error)?,
                        raw(self.max_entries.map(|n| n.to_string())).map_err(write_error)?,
                        raw(self.continuation.iter().cloned()).map_err(write_error)?,
                    ],
                )
            }
        }
    };
}
enquiry!(Hksal6, 6, NationalAccount);
enquiry!(Hksal7, 7, Account);
enquiry!(Hksal8, 8, Account);

impl Report {
    /// Reads account-independent fields shared by balance reports.
    fn read(seg: &ParsedSegment) -> Result<Self, Error> {
        let group = |i, n| Group::read(seg, i, n);
        let currency = group(2, 1)?.req(0, 3)?.parse()?;
        let amount = |i| group(i, 2)?.optional(|g| g.amount(0, currency));
        let report = Self {
            product: group(1, 1)?.req(0, 30)?.into(),
            currency,
            booked: group(3, 5)?.balance(currency)?,
            pending: group(4, 5)?.optional(|g| g.balance(currency))?,
            credit_line: amount(5)?,
            available: amount(6)?,
            used: amount(7)?,
            overdraft: amount(8)?,
            posted: group(9, 2)?.optional(|g| g.stamp(0))?,
            due: group(10, 1)?.opt(0, 8)?.map(date).transpose()?,
        };
        report.check_overdraft()?;
        Ok(report)
    }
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
    /// Validates and stages report fields without a segment header.
    fn groups(&self, account: RawDeg, attachable: Option<&Amount>) -> Result<Vec<RawDeg>, Error> {
        self.validate(attachable)?;
        Ok(vec![
            account,
            raw([self.product.clone()])?,
            raw([self.currency.to_string()])?,
            balance_group(&self.booked)?,
            self.pending
                .as_ref()
                .map(balance_group)
                .transpose()?
                .unwrap_or_default(),
            amount_group(self.credit_line.as_ref())?,
            amount_group(self.available.as_ref())?,
            amount_group(self.used.as_ref())?,
            amount_group(self.overdraft.as_ref())?,
            self.posted
                .as_ref()
                .map(|s| raw(stamp_fields(s)?))
                .transpose()?
                .unwrap_or_default(),
            raw(self.due.map(date_field).transpose()?)?,
            amount_group(attachable)?,
        ])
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
    (@attachment $s:ident) => { None };
    (@attachment $s:ident $field:ident) => { $s.$field.as_ref() };
    ($name:ident, $v:literal, $account:ty, $width:literal $(, $attachable:ident)?) => {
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
            type DecodeError = Error;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                super::check_reference::<Self>(seg)?;
                check(seg, $width)?;
                let report = Report::read(seg)?;
                Ok(Self {
                    account: <$account>::read(seg)?,
                    $($attachable: Group::read(seg, 11, 2)?
                        .optional(|g| g.amount(0, report.currency))?,)?
                    report,
                })
            }

            fn write(&self, w: &mut SegmentWriter) -> Result<(), WriteError> {
                let account = self.account.group().map_err(write_error)?;
                let attachable = report!(@attachment self $($attachable)?);
                let groups = self.report.groups(account, attachable).map_err(write_error)?;
                write_groups(w, &groups)
            }
        }
    };
}
report!(Hisal6, 6, NationalAccount, 11);
report!(Hisal7, 7, Account, 11);
report!(Hisal8, 8, Account, 12, attachable);

/// Defines bank parameters with their layout-specific permission fields.
macro_rules! parameters {
    ($name:ident, $v:literal, $width:literal, $serde:meta $(, $allowed:ident)?) => {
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
            type DecodeError = Error;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                super::check_reference::<Self>(seg)?;
                check(seg, $width)?;
                Ok(Self {
                    job: JobParameters::read(seg).map_err(|_| Error::Invalid("job parameters"))?,
                    $($allowed: flag(Group::read(seg, 3, 1)?.req(0, 1)?)?,)?
                })
            }

            fn write(&self, w: &mut SegmentWriter) -> Result<(), WriteError> {
                self.job.write(w);
                $(w.deg().de(if self.$allowed { b"J".as_slice() } else { b"N".as_slice() });)?
                Ok(())
            }
        }
    };
}
parameters!(Hisals6, 6, 3, serde(transparent));
parameters!(Hisals7, 7, 3, serde(transparent));
parameters!(
    Hisals8,
    8,
    4,
    serde(
        into = "payload::Parameters",
        try_from = "payload::Parameters"
    ),
    entry_count_allowed
);
