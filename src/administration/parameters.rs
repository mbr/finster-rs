//! Bank and user parameter data from FinTS 3.0 Formals D.2 and E.2-3.
//!
//! The account extension is carried as text; its JSON content, the bank's
//! authorization decisions and dialog-dependent conditions are not evaluated.

use crate::wire::{
    ParsedSegment,
    writer::{MessageWriter, WireText, WriteError},
};

/// Errors validating a parameter segment. Values are never logged.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ParameterError {
    /// No schema is available for this identifier and version.
    #[error("unsupported parameter segment")]
    Unsupported,
    /// A field or group's contents or cardinality violate its schema.
    #[error("invalid parameter field: {0}")]
    Invalid(&'static str),
    /// The common segment header could not be written.
    #[error("invalid parameter segment header")]
    Header(#[source] WriteError),
}

/// Identifies a financial institution (`kik`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BankId {
    /// Three-digit numeric country code, retaining leading zeros.
    pub country: String,
    /// National bank code where the country uses one.
    pub code: Option<String>,
}

/// General bank parameters (`HIBPA:3`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BankParameters {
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
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserParameters {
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

/// National account identification (`ktv`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountId {
    /// Account or custody account number.
    pub number: String,
    /// Additional qualifier distinguishing accounts with the same number.
    pub subaccount: Option<String>,
    /// Servicing institution.
    pub bank: BankId,
}

/// Limit applied to the account or an authorized transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Limit {
    /// Period code: `E`, `T`, `W`, `M` or `Z`.
    pub kind: String,
    /// Exact FinTS decimal and currency, when specified.
    pub amount: Option<(String, String)>,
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
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountParameters {
    /// National account identification, absent for non-account transactions.
    pub account: Option<AccountId>,
    /// International account number.
    pub iban: Option<String>,
    /// Customer identifier.
    pub customer_id: String,
    /// Bank's account classification.
    pub account_type: Option<u16>,
    /// Account currency.
    pub currency: Option<String>,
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

/// Version-specific parameter segment bodies, independent of header numbering.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParameterData {
    /// Bank parameter data.
    Bank(BankParameters),
    /// General user data.
    User(UserParameters),
    /// Account-specific data.
    Account(Box<AccountParameters>),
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
        country: req(g, offset, "country")?,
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
        (Some(v), Some(c)) => Some((v, c)),
        _ => return Err(ParameterError::Invalid("limit amount")),
    };
    Ok(Some(Limit {
        kind,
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

impl ParameterData {
    /// Decodes a supported segment, checking its complete body and version.
    pub fn decode(seg: &ParsedSegment) -> Result<Self> {
        let scalar = |i| group(seg, i, 1);
        let data = match (seg.seg_type(), seg.version()) {
            ("HIBPA", 3) => {
                check(seg.deg(9).is_none(), "bank parameters")?;
                Self::Bank(BankParameters {
                    bpd_version: number(&scalar(0)?, 0)?,
                    bank: bank_id(&group(seg, 1, 2)?, 0)?,
                    name: req(&scalar(2)?, 0, "bank name")?,
                    max_transactions: number(&scalar(3)?, 0)?,
                    languages: numbers(&group(seg, 4, 9)?)?,
                    versions: numbers(&group(seg, 5, 9)?)?,
                    max_message_size: num(&scalar(6)?, 0)?,
                    min_timeout: num(&scalar(7)?, 0)?,
                    max_timeout: num(&scalar(8)?, 0)?,
                })
            }
            ("HIUPA", 4) => {
                check(seg.deg(5).is_none(), "user parameters")?;
                Self::User(UserParameters {
                    user_id: req(&scalar(0)?, 0, "user ID")?,
                    upd_version: number(&scalar(1)?, 0)?,
                    unlisted: match number(&scalar(2)?, 0)? {
                        0 => UnlistedTransactions::Forbidden,
                        1 => UnlistedTransactions::CheckOnline,
                        _ => return Err(ParameterError::Invalid("UPD usage")),
                    },
                    name: opt(&scalar(3)?, 0),
                    extension: opt(&scalar(4)?, 0),
                })
            }
            ("HIUPD", 6) => Self::Account(Box::new(AccountParameters::decode(seg)?)),
            _ => return Err(ParameterError::Unsupported),
        };
        check(seg.reference().is_some(), "HKVVB reference")?;
        data.validate()?;
        Ok(data)
    }

    /// Writes a validated body referencing its `HKVVB` request.
    /// Validation errors leave the writer unchanged.
    pub fn encode(
        &self,
        writer: &mut MessageWriter<'_>,
        number: u16,
        reference: Option<u16>,
    ) -> Result<()> {
        self.validate()?;
        let (kind, version, mut groups) = match self {
            Self::Bank(b) => (
                "HIBPA",
                3,
                vec![
                    one(b.bpd_version),
                    b.bank.fields(),
                    one(&b.name),
                    one(b.max_transactions),
                    b.languages.iter().map(ToString::to_string).collect(),
                    b.versions.iter().map(ToString::to_string).collect(),
                    optional(b.max_message_size),
                    optional(b.min_timeout),
                    optional(b.max_timeout),
                ],
            ),
            Self::User(u) => (
                "HIUPA",
                4,
                vec![
                    one(&u.user_id),
                    one(u.upd_version),
                    one(match u.unlisted {
                        UnlistedTransactions::Forbidden => 0,
                        UnlistedTransactions::CheckOnline => 1,
                    }),
                    optional(u.name.as_ref()),
                    optional(u.extension.as_ref()),
                ],
            ),
            Self::Account(a) => ("HIUPD", 6, a.groups()),
        };
        while groups.last().is_some_and(Vec::is_empty) {
            groups.pop();
        }
        let reference = reference.ok_or(ParameterError::Invalid("HKVVB reference"))?;
        let mut segment = writer
            .segment_with_reference(kind, number, version, reference)
            .map_err(ParameterError::Header)?;
        for fields in groups {
            let mut deg = segment.deg();
            for field in fields {
                deg.de(WireText::an(&field).expect("validated parameter text"));
            }
        }
        Ok(())
    }

    /// Checks the common field constraints for both wire directions.
    fn validate(&self) -> Result<()> {
        match self {
            Self::Bank(b) => {
                b.bank.validate()?;
                an(&b.name, 60, "bank name")?;
                check(
                    b.bpd_version <= 999 && b.max_transactions <= 999,
                    "BPD number",
                )?;
                check(
                    (1..=9).contains(&b.languages.len())
                        && b.languages.iter().all(|l| (1..=3).contains(l)),
                    "languages",
                )?;
                check(
                    (1..=9).contains(&b.versions.len()) && b.versions.iter().all(|v| *v <= 999),
                    "versions",
                )?;
                check(
                    [b.max_message_size, b.min_timeout, b.max_timeout]
                        .into_iter()
                        .flatten()
                        .all(|v| v <= 9999),
                    "BPD size or timeout",
                )
            }
            Self::User(u) => {
                an(&u.user_id, 30, "user ID")?;
                check(u.upd_version <= 999, "UPD version")?;
                optional_an(&u.name, 35, "user name")?;
                optional_an(&u.extension, 2048, "user extension")
            }
            Self::Account(a) => a.validate(),
        }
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

/// Checks the shape of an ISO alphabetic currency code.
fn currency(s: &str) -> Result<()> {
    check(
        s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()),
        "currency",
    )
}

impl BankId {
    /// Checks `kik` fields, including the German BLZ profile.
    fn validate(&self) -> Result<()> {
        check(
            self.country.len() == 3 && self.country.bytes().all(|b| b.is_ascii_digit()),
            "country",
        )?;
        if self.country == "280" {
            check(
                self.code
                    .as_ref()
                    .is_some_and(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit())),
                "BLZ",
            )?;
        }
        optional_an(&self.code, 30, "bank code")
    }
    /// Builds the country and national code components.
    fn fields(&self) -> Group {
        let mut g = one(&self.country);
        g.extend(optional(self.code.as_ref()));
        g
    }
}

impl Limit {
    /// Checks the period-specific fields and canonical FinTS decimal.
    fn validate(&self) -> Result<()> {
        check(
            matches!(self.kind.as_str(), "E" | "T" | "W" | "M" | "Z"),
            "limit kind",
        )?;
        if let Some((v, c)) = &self.amount {
            check(
                self.kind != "Z"
                    && v.len() <= 15
                    && v.split_once(',').is_some_and(|(whole, frac)| {
                        !whole.is_empty()
                            && (whole == "0" || !whole.starts_with('0'))
                            && !frac.ends_with('0')
                            && whole
                                .bytes()
                                .chain(frac.bytes())
                                .all(|b| b.is_ascii_digit())
                    }),
                "limit amount",
            )?;
            currency(c)?;
        }
        check(
            self.days
                .is_none_or(|d| self.kind == "Z" && (1..=999).contains(&d)),
            "limit days",
        )
    }
    /// Builds the positional kind, amount and optional rolling period.
    fn fields(&self) -> Group {
        let mut g = one(&self.kind);
        if let Some((v, c)) = &self.amount {
            g.extend([v.clone(), c.clone()]);
        }
        if let Some(d) = self.days {
            g.resize(3, String::new());
            g.push(d.to_string());
        }
        g
    }
}

impl AccountParameters {
    /// Reads the fixed fields and repeated transaction groups.
    fn decode(seg: &ParsedSegment) -> Result<Self> {
        let scalar = |i| group(seg, i, 1);
        check(seg.deg(10 + PERMISSIONS).is_none(), "account parameters")?;
        let g = group(seg, 0, 4)?;
        let account = if g.is_empty() {
            None
        } else {
            Some(AccountId {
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
        Ok(Self {
            account,
            iban: opt(&scalar(1)?, 0)
                .map(|s| {
                    // E.3 permits dropping the 35th character from legacy IBANs.
                    an(&s, 35, "IBAN")?;
                    Ok(s.chars().take(34).collect())
                })
                .transpose()?,
            customer_id: req(&scalar(2)?, 0, "customer ID")?,
            account_type: num(&scalar(3)?, 0)?,
            currency: opt(&scalar(4)?, 0),
            holder: req(&scalar(5)?, 0, "account holder")?,
            holder2: opt(&scalar(6)?, 0),
            product: opt(&scalar(7)?, 0),
            limit: limit(&group(seg, 8, 4)?, 0)?,
            permissions,
            extension: opt(&scalar(9 + PERMISSIONS)?, 0),
        })
    }
    /// Checks account fields and mutually exclusive limit scopes.
    fn validate(&self) -> Result<()> {
        if let Some(a) = &self.account {
            an(&a.number, 30, "account number")?;
            optional_an(&a.subaccount, 30, "subaccount")?;
            a.bank.validate()?;
        }
        optional_an(&self.iban, 34, "IBAN")?;
        an(&self.customer_id, 30, "customer ID")?;
        check(
            self.account_type.is_none_or(|v| (1..=99).contains(&v)),
            "account type",
        )?;
        if let Some(c) = &self.currency {
            currency(c)?;
        }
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
                    g.extend(a.bank.fields());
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
