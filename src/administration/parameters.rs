//! Bank and user parameter data from FinTS 3.0 Formals D.2 and E.2-3.
//!
//! The account extension is carried as text; its JSON content, the bank's
//! authorization decisions and dialog-dependent conditions are not evaluated.

mod body;

use std::{fmt, str::FromStr};

use super::NumberedPayload;
use crate::{
    field::{Amount, BankId, CurrencyCode, Iban, NationalAccount},
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText, WriteError},
    },
};

/// Errors validating a parameter segment. Values are never logged.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ParameterError {
    /// A field or group's contents or cardinality violate its schema.
    #[error("invalid parameter field: {0}")]
    Invalid(&'static str),
}

/// General bank parameters (`HIBPA:3`).
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "body::BankParameters")]
pub struct Hibpa3 {
    /// Revision of the bank parameter data.
    pub bpd_version: u16,
    /// Institution to which the parameters apply.
    pub bank: BankId,
    /// Institution's display name.
    pub name: String,
    /// Maximum distinct business transaction types per message (zero: unlimited).
    pub max_transactions: u16,
    /// Supported language codes in transmission order.
    pub languages: Vec<u16>,
    /// Supported protocol versions in transmission order.
    pub versions: Vec<u16>,
    /// Maximum message size in kilobytes.
    pub max_message_size: Option<u16>,
    /// Earliest keep-alive in seconds.
    pub min_timeout: Option<u16>,
    /// Expected dialog timeout in seconds.
    pub max_timeout: Option<u16>,
}

/// Interpretation of transactions not listed in the UPD.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnlistedTransactions {
    /// Not authorized.
    Forbidden,
    /// Must be checked with the bank.
    CheckOnline,
}

/// General user parameters (`HIUPA:4`).
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "body::UserParameters")]
pub struct Hiupa4 {
    /// User to whom the parameters apply.
    pub user_id: String,
    /// Revision of the user parameter data.
    pub upd_version: u16,
    /// Authorization semantics of the transaction list.
    pub unlisted: UnlistedTransactions,
    /// Display name supplied by the bank.
    pub name: Option<String>,
    /// Bilateral extension text.
    pub extension: Option<String>,
}

/// Period covered by an account or transaction limit (Formals E.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LimitKind {
    /// Limit per individual order.
    SingleOrder,
    /// Limit per day.
    Daily,
    /// Limit per week.
    Weekly,
    /// Limit per month.
    Monthly,
    /// Limit over a rolling number of days.
    Rolling,
}

impl FromStr for LimitKind {
    type Err = ParameterError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "E" => Ok(Self::SingleOrder),
            "T" => Ok(Self::Daily),
            "W" => Ok(Self::Weekly),
            "M" => Ok(Self::Monthly),
            "Z" => Ok(Self::Rolling),
            _ => Err(ParameterError::Invalid("limit kind")),
        }
    }
}

impl fmt::Display for LimitKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SingleOrder => "E",
            Self::Daily => "T",
            Self::Weekly => "W",
            Self::Monthly => "M",
            Self::Rolling => "Z",
        })
    }
}

/// Limit applied to the account or an authorized transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Limit {
    /// Period code: `E`, `T`, `W`, `M` or `Z`.
    pub kind: LimitKind,
    /// Exact FinTS decimal and currency, when specified.
    pub amount: Option<Amount>,
    /// Number of days for a rolling limit.
    pub days: Option<u16>,
}

/// An authorized transaction with its signature and limit requirements.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Permission {
    /// Transaction identifier.
    pub transaction: String,
    /// Required signature count.
    pub signatures: u16,
    /// Transaction-specific limit.
    pub limit: Option<Limit>,
}

/// Account-specific user parameters (`HIUPD:6`).
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Hiupd6 {
    /// National account identification, absent for non-account transactions.
    pub account: Option<NationalAccount>,
    /// International account number.
    pub iban: Option<Iban>,
    /// Customer identifier.
    pub customer_id: String,
    /// Bank's account classification.
    pub account_type: Option<u16>,
    /// Account currency.
    pub currency: Option<CurrencyCode>,
    /// Primary holder name.
    pub holder: String,
    /// Additional holder name.
    pub holder2: Option<String>,
    /// Account product description.
    pub product: Option<String>,
    /// Account-wide limit, exclusive of transaction limits.
    pub limit: Option<Limit>,
    /// Authorized business transactions in transmission order.
    pub permissions: Vec<Permission>,
    /// Account extension text (Formals E.3.1).
    pub extension: Option<String>,
}

/// Result of a schema check.
type Result<T> = std::result::Result<T, ParameterError>;

/// Checks a schema condition without including customer data in errors.
fn check(condition: bool, field: &'static str) -> Result<()> {
    condition
        .then_some(())
        .ok_or(ParameterError::Invalid(field))
}

/// A flat DEG with its omitted components in place.
type Group = Vec<String>;

/// Reads an optional component, including an omitted trailing component.
fn opt(g: &[String], i: usize) -> Option<String> {
    g.get(i).filter(|s| !s.is_empty()).cloned()
}

/// Reads a mandatory component.
fn req(g: &[String], i: usize, field: &'static str) -> Result<String> {
    opt(g, i).ok_or(ParameterError::Invalid(field))
}

/// Reads an optional canonical unsigned number.
fn num(g: &[String], i: usize) -> Result<Option<u16>> {
    opt(g, i)
        .map(|s| {
            let n: u16 = s.parse().map_err(|_| ParameterError::Invalid("num"))?;
            check(s == n.to_string(), "num")?;
            Ok(n)
        })
        .transpose()
}

/// Reads a mandatory number.
fn number(g: &[String], i: usize) -> Result<u16> {
    num(g, i)?.ok_or(ParameterError::Invalid("num"))
}

/// Reads one bounded text group from the parsed body.
fn group(seg: &ParsedSegment, i: usize, max: usize) -> Result<Group> {
    let Some(g) = seg.deg(i) else {
        return Ok(Vec::new());
    };
    check(g.0.len() <= max, "group width")?;
    g.0.iter()
        .enumerate()
        .map(|(j, de)| {
            check(!seg.is_binary(i, j) && de.0.len() <= 2048, "text element")?;
            Ok(de.0.iter().copied().map(char::from).collect())
        })
        .collect()
}

/// Reads the bank identifier at an offset within a possibly nested group.
fn bank_id(g: &[String], offset: usize) -> Result<BankId> {
    Ok(BankId {
        country: req(g, offset, "country")?
            .parse()
            .map_err(|_| ParameterError::Invalid("country"))?,
        code: opt(g, offset + 1),
    })
}

/// Reads an optional flattened limit and rejects partially present amounts.
fn limit(g: &[String], i: usize) -> Result<Option<Limit>> {
    let Some(kind) = opt(g, i) else {
        check(g.iter().skip(i).all(String::is_empty), "limit kind")?;
        return Ok(None);
    };
    let amount = match (opt(g, i + 1), opt(g, i + 2)) {
        (None, None) => None,
        (Some(v), Some(c)) => Some(Amount {
            value: v
                .parse()
                .map_err(|_| ParameterError::Invalid("limit amount"))?,
            currency: c.parse().map_err(|_| ParameterError::Invalid("currency"))?,
        }),
        _ => return Err(ParameterError::Invalid("limit amount")),
    };
    Ok(Some(Limit {
        kind: kind.parse()?,
        amount,
        days: num(g, i + 3)?,
    }))
}

/// Converts all components in a group into mandatory numbers.
fn numbers(g: &[String]) -> Result<Vec<u16>> {
    (0..g.len()).map(|i| number(g, i)).collect()
}

/// Maximum number of transaction DEGs before the extension (Formals E.3).
const PERMISSIONS: usize = 999;

impl NumberedPayload for Hibpa3 {
    const REQUIRES_REFERENCE: bool = true;
}

impl NumberedPayload for Hiupa4 {
    const REQUIRES_REFERENCE: bool = true;
}

impl NumberedPayload for Hiupd6 {
    const REQUIRES_REFERENCE: bool = true;
}

impl From<ParameterError> for WriteError {
    fn from(error: ParameterError) -> Self {
        match error {
            ParameterError::Invalid(field) => Self::InvalidField(field),
        }
    }
}

/// Writes positional fields, omitting trailing absent groups.
fn write_groups(
    segment: &mut SegmentWriter,
    mut groups: Vec<Group>,
) -> std::result::Result<(), WriteError> {
    while groups.last().is_some_and(Vec::is_empty) {
        groups.pop();
    }
    for fields in groups {
        let mut deg = segment.deg();
        for field in fields {
            deg.de(WireText::an(&field)?);
        }
    }
    Ok(())
}

impl SegmentPayload for Hibpa3 {
    type DecodeError = ParameterError;

    const TYPE: &'static str = "HIBPA";
    const VERSION: u16 = 3;
    fn write(&self, seg: &mut SegmentWriter) -> std::result::Result<(), WriteError> {
        self.validate()?;
        write_groups(
            seg,
            vec![
                one(self.bpd_version),
                bank_fields(&self.bank),
                one(&self.name),
                one(self.max_transactions),
                self.languages.iter().map(ToString::to_string).collect(),
                self.versions.iter().map(ToString::to_string).collect(),
                optional(self.max_message_size),
                optional(self.min_timeout),
                optional(self.max_timeout),
            ],
        )
    }

    fn decode_body(seg: &ParsedSegment) -> Result<Self> {
        check(seg.reference().is_some(), "HKVVB reference")?;
        check(seg.deg(9).is_none(), "bank parameters")?;
        let scalar = |i| group(seg, i, 1);
        let data = Self {
            bpd_version: number(&scalar(0)?, 0)?,
            bank: bank_id(&group(seg, 1, 2)?, 0)?,
            name: req(&scalar(2)?, 0, "bank name")?,
            max_transactions: number(&scalar(3)?, 0)?,
            languages: numbers(&group(seg, 4, 9)?)?,
            versions: numbers(&group(seg, 5, 9)?)?,
            max_message_size: num(&scalar(6)?, 0)?,
            min_timeout: num(&scalar(7)?, 0)?,
            max_timeout: num(&scalar(8)?, 0)?,
        };
        data.validate()?;
        Ok(data)
    }
}

impl Hibpa3 {
    /// Checks the bank capabilities and numeric bounds.
    fn validate(&self) -> Result<()> {
        validate_bank(&self.bank)?;
        an(&self.name, 60, "bank name")?;
        check(
            self.bpd_version <= 999 && self.max_transactions <= 999,
            "BPD number",
        )?;
        check(
            (1..=9).contains(&self.languages.len())
                && self.languages.iter().all(|l| (1..=3).contains(l)),
            "languages",
        )?;
        check(
            (1..=9).contains(&self.versions.len()) && self.versions.iter().all(|v| *v <= 999),
            "versions",
        )?;
        check(
            [self.max_message_size, self.min_timeout, self.max_timeout]
                .into_iter()
                .flatten()
                .all(|v| v <= 9999),
            "BPD size or timeout",
        )
    }
}

impl SegmentPayload for Hiupa4 {
    type DecodeError = ParameterError;

    const TYPE: &'static str = "HIUPA";
    const VERSION: u16 = 4;
    fn write(&self, seg: &mut SegmentWriter) -> std::result::Result<(), WriteError> {
        self.validate()?;
        write_groups(
            seg,
            vec![
                one(&self.user_id),
                one(self.upd_version),
                one(match self.unlisted {
                    UnlistedTransactions::Forbidden => 0,
                    UnlistedTransactions::CheckOnline => 1,
                }),
                optional(self.name.as_ref()),
                optional(self.extension.as_ref()),
            ],
        )
    }

    fn decode_body(seg: &ParsedSegment) -> Result<Self> {
        check(seg.reference().is_some(), "HKVVB reference")?;
        check(seg.deg(5).is_none(), "user parameters")?;
        let scalar = |i| group(seg, i, 1);
        let data = Self {
            user_id: req(&scalar(0)?, 0, "user ID")?,
            upd_version: number(&scalar(1)?, 0)?,
            unlisted: match number(&scalar(2)?, 0)? {
                0 => UnlistedTransactions::Forbidden,
                1 => UnlistedTransactions::CheckOnline,
                _ => return Err(ParameterError::Invalid("UPD usage")),
            },
            name: opt(&scalar(3)?, 0),
            extension: opt(&scalar(4)?, 0),
        };
        data.validate()?;
        Ok(data)
    }
}

impl Hiupa4 {
    /// Checks the general user data.
    fn validate(&self) -> Result<()> {
        an(&self.user_id, 30, "user ID")?;
        check(self.upd_version <= 999, "UPD version")?;
        optional_an(&self.name, 35, "user name")?;
        optional_an(&self.extension, 2048, "user extension")
    }
}

/// Builds a scalar group.
fn one(value: impl ToString) -> Group {
    vec![value.to_string()]
}

/// Builds a possibly absent scalar group.
fn optional(value: Option<impl ToString>) -> Group {
    value.map(one).unwrap_or_default()
}

/// Checks a nonempty, unpadded FinTS alphanumeric value.
fn an(s: &str, max: usize, field: &'static str) -> Result<()> {
    check(
        s.trim_matches(' ') == s && WireText::an_required(s, max, field).is_ok(),
        field,
    )
}

/// Checks a supplied optional alphanumeric field.
fn optional_an(s: &Option<String>, max: usize, field: &'static str) -> Result<()> {
    s.as_ref().map_or(Ok(()), |s| an(s, max, field))
}

/// Checks `kik` fields, including the German BLZ profile.
fn validate_bank(bank: &BankId) -> Result<()> {
    bank.validate_german_blz()
        .map_err(|_| ParameterError::Invalid("BLZ"))?;
    optional_an(&bank.code, 30, "bank code")
}

/// Builds the country and national code components.
fn bank_fields(bank: &BankId) -> Group {
    let mut g = one(bank.country);
    g.extend(optional(bank.code.as_ref()));
    g
}

impl Limit {
    /// Checks the period-specific amount and day count.
    fn validate(&self) -> Result<()> {
        check(
            self.amount.is_none() || self.kind != LimitKind::Rolling,
            "limit amount",
        )?;
        check(
            self.days
                .is_none_or(|d| self.kind == LimitKind::Rolling && (1..=999).contains(&d)),
            "limit days",
        )
    }
    /// Builds the positional kind, amount and optional rolling period.
    fn fields(&self) -> Group {
        let mut g = one(self.kind);
        if let Some(amount) = &self.amount {
            g.extend([amount.value.to_string(), amount.currency.to_string()]);
        }
        if let Some(d) = self.days {
            g.resize(3, String::new());
            g.push(d.to_string());
        }
        g
    }
}

impl SegmentPayload for Hiupd6 {
    type DecodeError = ParameterError;

    const TYPE: &'static str = "HIUPD";
    const VERSION: u16 = 6;
    fn write(&self, seg: &mut SegmentWriter) -> std::result::Result<(), WriteError> {
        self.validate()?;
        write_groups(seg, self.groups())
    }

    fn decode_body(seg: &ParsedSegment) -> Result<Self> {
        check(seg.reference().is_some(), "HKVVB reference")?;
        let scalar = |i| group(seg, i, 1);
        check(seg.deg(10 + PERMISSIONS).is_none(), "account parameters")?;
        let g = group(seg, 0, 4)?;
        let account = if g.is_empty() {
            None
        } else {
            Some(NationalAccount {
                number: req(&g, 0, "account number")?,
                subaccount: opt(&g, 1),
                bank: bank_id(&g, 2)?,
            })
        };
        let mut permissions = Vec::new();
        for i in 0..PERMISSIONS {
            if seg.deg(9 + i).is_none() {
                break;
            }
            let g = group(seg, 9 + i, 6)?;
            if g.is_empty() {
                continue;
            }
            check(i == permissions.len(), "gap in permissions")?;
            permissions.push(Permission {
                transaction: req(&g, 0, "transaction")?,
                signatures: number(&g, 1)?,
                limit: limit(&g, 2)?,
            });
        }
        let data = Self {
            account,
            iban: opt(&scalar(1)?, 0)
                .map(|s| {
                    // E.3 permits dropping the 35th character from legacy IBANs.
                    an(&s, 35, "IBAN")?;
                    s.chars()
                        .take(34)
                        .collect::<String>()
                        .parse()
                        .map_err(|_| ParameterError::Invalid("IBAN"))
                })
                .transpose()?,
            customer_id: req(&scalar(2)?, 0, "customer ID")?,
            account_type: num(&scalar(3)?, 0)?,
            currency: opt(&scalar(4)?, 0)
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| ParameterError::Invalid("currency"))?,
            holder: req(&scalar(5)?, 0, "account holder")?,
            holder2: opt(&scalar(6)?, 0),
            product: opt(&scalar(7)?, 0),
            limit: limit(&group(seg, 8, 4)?, 0)?,
            permissions,
            extension: opt(&scalar(9 + PERMISSIONS)?, 0),
        };
        data.validate()?;
        Ok(data)
    }
}

impl Hiupd6 {
    /// Checks account fields and mutually exclusive limit scopes.
    fn validate(&self) -> Result<()> {
        if let Some(a) = &self.account {
            an(&a.number, 30, "account number")?;
            optional_an(&a.subaccount, 30, "subaccount")?;
            validate_bank(&a.bank)?;
        }
        an(&self.customer_id, 30, "customer ID")?;
        check(
            self.account_type.is_none_or(|v| (1..=99).contains(&v)),
            "account type",
        )?;
        an(&self.holder, 35, "account holder")?;
        optional_an(&self.holder2, 35, "account holder")?;
        optional_an(&self.product, 30, "account product")?;
        if let Some(l) = &self.limit {
            l.validate()?;
        }
        check(self.permissions.len() <= PERMISSIONS, "permission count")?;
        for p in &self.permissions {
            an(&p.transaction, 6, "transaction")?;
            check(p.signatures <= 3, "signature count")?;
            if let Some(l) = &p.limit {
                check(self.limit.is_none(), "conflicting limits")?;
                l.validate()?;
            }
        }
        optional_an(&self.extension, 2048, "account extension")
    }
    /// Flattens the account body, reserving repetition slots before extensions.
    fn groups(&self) -> Vec<Group> {
        let mut groups = vec![
            self.account
                .as_ref()
                .map(|a| {
                    let mut g = vec![a.number.clone(), a.subaccount.clone().unwrap_or_default()];
                    g.extend(bank_fields(&a.bank));
                    g
                })
                .unwrap_or_default(),
            optional(self.iban.as_ref()),
            one(&self.customer_id),
            optional(self.account_type),
            optional(self.currency.as_ref()),
            one(&self.holder),
            optional(self.holder2.as_ref()),
            optional(self.product.as_ref()),
            self.limit.as_ref().map(Limit::fields).unwrap_or_default(),
        ];
        for p in &self.permissions {
            let mut g = vec![p.transaction.clone(), p.signatures.to_string()];
            if let Some(l) = &p.limit {
                g.extend(l.fields());
            }
            groups.push(g);
        }
        if let Some(e) = &self.extension {
            groups.resize_with(9 + PERMISSIONS, Vec::new);
            groups.push(one(e));
        }
        groups
    }
}
