//! Bank and user parameter data from FinTS 3.0 Formals D.2 and E.2-3.
//!
//! The account extension is carried as text; its JSON content, the bank's
//! authorization decisions and dialog-dependent conditions are not evaluated.

pub(crate) mod body;

use std::{fmt, str::FromStr};

use crate::{
    field::{Amount, BankId},
    segments::hi::{Hibpa3, Hiupa4, Hiupd6},
    wire::writer::WireText,
};

/// Errors validating a parameter segment. Values are never logged.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ParameterError {
    /// A field or group's contents or cardinality violate its schema.
    #[error("invalid parameter field: {0}")]
    Invalid(&'static str),
}

/// Interpretation of transactions not listed in the UPD.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnlistedTransactions {
    /// Not authorized.
    Forbidden,
    /// Must be checked with the bank.
    CheckOnline,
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

impl Hiupa4 {
    /// Checks the general user data.
    fn validate(&self) -> Result<()> {
        an(&self.user_id, 30, "user ID")?;
        check(self.upd_version <= 999, "UPD version")?;
        optional_an(&self.name, 35, "user name")?;
        optional_an(&self.extension, 2048, "user extension")
    }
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
    let mut g = vec![bank.country.to_string()];
    g.extend(bank.code.iter().cloned());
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
        let mut g = vec![self.kind.to_string()];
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
}
