//! Balance enquiries, reports and bank parameters (Messages C.2.1.2).
//!
//! This codec checks segment-local constraints. Account entitlements, the
//! previous continuation token, card account status and negotiated options
//! require dialog context and are not inferred from product names.

use jiff::civil::{Date, Time};

use crate::{
    business::{Error, check_header, reject_binary, value::Value},
    wire::{ParsedSegment, RawDe, RawDeg, RawSegment, writer::WireText},
};

/// Supported balance enquiry layouts.
pub const LAYOUTS: &[(&str, u16)] = &[
    ("HKSAL", 6),
    ("HKSAL", 7),
    ("HKSAL", 8),
    ("HISAL", 6),
    ("HISAL", 7),
    ("HISAL", 8),
    ("HISALS", 6),
    ("HISALS", 7),
    ("HISALS", 8),
];

/// A domestic account and its institution (`ktv`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct National {
    /// Bank-assigned account or custody number.
    pub number: String,
    /// Bank-assigned disambiguator, when specified in UPD.
    pub subaccount: Option<String>,
    /// Three-digit FinTS country code.
    pub country: String,
    /// National institution identifier, if used by the country.
    pub bank: Option<String>,
}

/// An account's international identifiers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct International {
    /// International bank account number.
    pub iban: String,
    /// Institution identifier.
    pub bic: String,
}

/// Identifiers of a single account (`ktv` or `kti`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    /// National details, mandatory in version 6.
    pub national: Option<National>,
    /// International details, allowed from version 7 onward.
    pub international: Option<International>,
}

/// Unsigned amount with exact decimal precision (`btg`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Amount {
    /// Canonical unsigned decimal with a mandatory comma (`wrt`).
    pub value: Value,
    /// Three-letter uppercase currency code.
    pub currency: String,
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
pub struct Response {
    /// Account being reported.
    pub account: Account,
    /// Institution's product name.
    pub product: String,
    /// Account currency, shared by every reported amount.
    pub currency: String,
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
    /// Amount subject to attachment at month change (version 8).
    pub attachable: Option<Amount>,
}

/// Typed bodies of the balance enquiry family.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Sal {
    /// Customer enquiry (`HKSAL`).
    Request {
        /// Segment version.
        version: u16,
        /// Customer account, including when requesting all accounts.
        account: Account,
        /// Request balances for all accounts.
        all_accounts: bool,
        /// Maximum entries per reply.
        max_entries: Option<u16>,
        /// Bank's continuation token.
        continuation: Option<String>,
    },
    /// Single account report (`HISAL`).
    Response {
        /// Segment version.
        version: u16,
        /// Reported account details and amounts.
        data: Box<Response>,
    },
    /// Bank parameters (`HISALS`).
    Parameters {
        /// Segment version.
        version: u16,
        /// Maximum number of orders per message.
        max_orders: u16,
        /// Minimum required signatures.
        min_signatures: u8,
        /// Required security class.
        security_class: u8,
        /// Whether an entry count may be specified (version 8 only).
        entry_count_allowed: Option<bool>,
    },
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
    /// Parses the domestic and international identifier positions.
    fn account(&self, v: u16) -> Result<Account, Error> {
        let offset = if v == 6 { 0 } else { 2 };
        let international =
            if offset != 0 && (self.opt(0, 34)?.is_some() || self.opt(1, 11)?.is_some()) {
                Some(International {
                    iban: self.req(0, 34)?.into(),
                    bic: self.req(1, 11)?.into(),
                })
            } else {
                None
            };
        let national =
            if international.is_none() || self.0.iter().skip(offset).any(|s| !s.is_empty()) {
                let country = self.req(offset + 2, 3)?;
                if country.len() != 3 || !digits(country) {
                    return Err(Error::Invalid("SAL bank country"));
                }
                let bank = self.opt(offset + 3, 30)?;
                check_bank(country, bank)?;
                Some(National {
                    number: self.req(offset, 30)?.into(),
                    subaccount: self.opt(offset + 1, 30)?.map(str::to_owned),
                    country: country.into(),
                    bank: bank.map(str::to_owned),
                })
            } else {
                None
            };
        Ok(Account {
            international,
            national,
        })
    }
    /// Reads a canonical FinTS decimal magnitude and the account currency.
    fn amount(&self, i: usize, currency: &str) -> Result<Amount, Error> {
        let value = self.req(i, 15)?.parse()?;
        if self.req(i + 1, 3)? != currency {
            return Err(Error::Invalid("SAL currency mismatch"));
        }
        Ok(Amount {
            value,
            currency: currency.into(),
        })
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
    fn balance(&self, currency: &str) -> Result<Balance, Error> {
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
    /// Reads the international account layout shared with other enquiries.
    pub(crate) fn decode_kti(seg: &ParsedSegment, index: usize) -> Result<Self, Error> {
        let fields = Group::read(seg, index, 6)?;
        if (0..fields.0.len()).any(|i| seg.is_binary(index, i)) {
            return Err(Error::Invalid("binary account identifier"));
        }
        fields.account(7)
    }
    /// Writes and validates an international account group.
    pub(crate) fn encode_kti(&self) -> Result<RawDeg, Error> {
        let group = account_group(self, 7)?;
        if &Group::from_fields(&group.0, 6)?.account(7)? != self {
            return Err(Error::Invalid("unrepresentable account"));
        }
        Ok(group)
    }
}

/// Checks all bytes of an ASCII digit sequence.
fn digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

/// Applies the national institution identifier layouts listed in Messages E.5.
fn check_bank(country: &str, bank: Option<&str>) -> Result<(), Error> {
    if super::institution::valid(country, bank.unwrap_or_default()) {
        Ok(())
    } else {
        Err(Error::Invalid("SAL national bank code"))
    }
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

impl Sal {
    /// Decodes a supported balance segment and validates its local constraints.
    pub fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        let version = seg.version();
        if !LAYOUTS.contains(&(seg.seg_type(), version)) {
            return Err(Error::Unsupported);
        }
        check_header(seg.seg_type(), seg.seg_num(), seg.reference())?;
        reject_binary(seg)?;
        let group = |i, n| Group::read(seg, i, n);
        let account = || {
            if version == 6 {
                group(0, 4)?.account(version)
            } else {
                Account::decode_kti(seg, 0)
            }
        };
        let body = match seg.seg_type() {
            "HKSAL" => {
                if seg.deg(4).is_some() {
                    return Err(Error::Invalid("HKSAL width"));
                }
                Self::Request {
                    version,
                    account: account()?,
                    all_accounts: flag(group(1, 1)?.req(0, 1)?)?,
                    max_entries: group(2, 1)?
                        .opt(0, 4)?
                        .map(|s| num(s, 1, 9999))
                        .transpose()?,
                    continuation: group(3, 1)?.opt(0, 35)?.map(str::to_owned),
                }
            }
            "HISALS" => {
                if seg.deg(if version == 8 { 4 } else { 3 }).is_some() {
                    return Err(Error::Invalid("HISALS width"));
                }
                Self::Parameters {
                    version,
                    max_orders: num(group(0, 1)?.req(0, 3)?, 0, 999)?,
                    min_signatures: num(group(1, 1)?.req(0, 1)?, 0, 3)? as u8,
                    security_class: num(group(2, 1)?.req(0, 1)?, 0, 4)? as u8,
                    entry_count_allowed: if version == 8 {
                        Some(flag(group(3, 1)?.req(0, 1)?)?)
                    } else {
                        None
                    },
                }
            }
            "HISAL" => {
                if seg.deg(if version == 8 { 12 } else { 11 }).is_some() {
                    return Err(Error::Invalid("HISAL width"));
                }
                let currency = group(2, 1)?.req(0, 3)?.to_owned();
                if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
                    return Err(Error::Invalid("SAL currency"));
                }
                let amount = |i| group(i, 2)?.optional(|g| g.amount(0, &currency));
                let available: Option<Amount> = amount(6)?;
                let overdraft = amount(8)?;
                if overdraft.is_some()
                    && !available
                        .as_ref()
                        .is_some_and(|a| a.value.coefficient() == 0)
                {
                    return Err(Error::Invalid("SAL overdraft with available funds"));
                }
                Self::Response {
                    version,
                    data: Box::new(Response {
                        account: account()?,
                        product: group(1, 1)?.req(0, 30)?.into(),
                        booked: group(3, 5)?.balance(&currency)?,
                        pending: group(4, 5)?.optional(|g| g.balance(&currency))?,
                        credit_line: amount(5)?,
                        available,
                        used: amount(7)?,
                        overdraft,
                        posted: group(9, 2)?.optional(|g| g.stamp(0))?,
                        due: group(10, 1)?.opt(0, 8)?.map(date).transpose()?,
                        attachable: amount(11)?,
                        currency,
                    }),
                }
            }
            _ => return Err(Error::Unsupported),
        };
        Ok(body)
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
/// Writes a local stamp to adjacent fields.
fn stamp_fields(stamp: &Timestamp) -> [String; 2] {
    [
        stamp.date.strftime("%Y%m%d").to_string(),
        stamp
            .time
            .map(|t| t.strftime("%H%M%S").to_string())
            .unwrap_or_default(),
    ]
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
        b.amount.currency.clone(),
    ]
    .into_iter()
    .chain(stamp_fields(&b.as_of)))
}
/// Writes version-specific flattened account identifiers.
fn account_group(a: &Account, v: u16) -> Result<RawDeg, Error> {
    let mut fields = Vec::new();
    if v != 6 {
        fields.extend(
            a.international
                .as_ref()
                .map(|a| [a.iban.clone(), a.bic.clone()])
                .unwrap_or_default(),
        );
    }
    if let Some(n) = &a.national {
        fields.extend([
            n.number.clone(),
            n.subaccount.clone().unwrap_or_default(),
            n.country.clone(),
            n.bank.clone().unwrap_or_default(),
        ])
    }
    raw(fields)
}
/// Writes an optional currency amount, retaining its group slot.
fn amount_group(a: Option<&Amount>) -> Result<RawDeg, Error> {
    match a {
        Some(a) => raw([a.value.to_string(), a.currency.clone()]),
        None => Ok(RawDeg::default()),
    }
}
/// Writes a `jn` value.
fn yn(b: bool) -> String {
    if b { "J" } else { "N" }.into()
}

impl Sal {
    /// Encodes a canonical shortened segment using the supplied header numbers.
    pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<RawSegment, Error> {
        let (id, version) = match self {
            Self::Request { version, .. } => ("HKSAL", *version),
            Self::Response { version, .. } => ("HISAL", *version),
            Self::Parameters { version, .. } => ("HISALS", *version),
        };
        if !LAYOUTS.contains(&(id, version)) {
            return Err(Error::Unsupported);
        }
        let mut groups = vec![raw([
            id.into(),
            number.to_string(),
            version.to_string(),
            reference.map(|n| n.to_string()).unwrap_or_default(),
        ])?];
        match self {
            Self::Request {
                account,
                all_accounts,
                max_entries,
                continuation,
                ..
            } => groups.extend([
                account_group(account, version)?,
                raw([yn(*all_accounts)])?,
                raw(max_entries.map(|n| n.to_string()))?,
                raw(continuation.iter().cloned())?,
            ]),
            Self::Parameters {
                max_orders,
                min_signatures,
                security_class,
                entry_count_allowed,
                ..
            } => groups.extend([
                raw([max_orders.to_string()])?,
                raw([min_signatures.to_string()])?,
                raw([security_class.to_string()])?,
                raw(entry_count_allowed.map(yn))?,
            ]),
            Self::Response { data: d, .. } => groups.extend([
                account_group(&d.account, version)?,
                raw([d.product.clone()])?,
                raw([d.currency.clone()])?,
                balance_group(&d.booked)?,
                d.pending
                    .as_ref()
                    .map(balance_group)
                    .transpose()?
                    .unwrap_or_default(),
                amount_group(d.credit_line.as_ref())?,
                amount_group(d.available.as_ref())?,
                amount_group(d.used.as_ref())?,
                amount_group(d.overdraft.as_ref())?,
                d.posted
                    .as_ref()
                    .map(|s| raw(stamp_fields(s)))
                    .transpose()?
                    .unwrap_or_default(),
                raw(d.due.map(|s| s.strftime("%Y%m%d").to_string()))?,
                amount_group(d.attachable.as_ref())?,
            ]),
        }
        while groups.last().is_some_and(|g| g.0.is_empty()) {
            groups.pop();
        }
        let raw = RawSegment(groups);
        // Use the same schema check in both directions. Equality also rejects
        // values that would silently disappear during shortening or formatting.
        let parsed =
            ParsedSegment::from_raw(raw.clone()).map_err(|_| Error::Invalid("SAL header"))?;
        if &Self::decode(&parsed)? != self {
            return Err(Error::Invalid("unrepresentable SAL value"));
        }
        Ok(raw)
    }
}
