//! Positional Serde schemas for bank and user parameter bodies.

use serde::{Serialize, Serializer, ser::Error as _};

use super::{
    Limit, PERMISSIONS, ParameterError, Permission, Result, UnlistedTransactions, an, bank_fields,
    bank_id, check, limit, num, number, numbers, opt, req,
};
use crate::{
    field::{BankId, NationalAccount},
    segments::hi::{Hibpa3, Hiupa4, Hiupd6},
    serde::value::{Body, Element, Group},
};

/// Maps flattened text fields to positional elements, retaining internal holes.
fn fields(values: impl IntoIterator<Item = String>) -> Group {
    Group(
        values
            .into_iter()
            .map(|s| {
                if s.is_empty() {
                    Element::Omitted
                } else {
                    Element::Text(s)
                }
            })
            .collect(),
    )
}

/// Enforces the declared group width and rejects transparent data in text slots.
fn components(group: Group, width: usize) -> Result<Vec<String>> {
    check(group.0.len() <= width, "group width")?;
    group
        .0
        .into_iter()
        .map(|element| match element {
            Element::Omitted => Ok(String::new()),
            Element::Text(text) if text.chars().count() <= 2048 => Ok(text),
            _ => Err(ParameterError::Invalid("text element")),
        })
        .collect()
}

/// Omits the unused tail of the physical body without losing internal slots.
fn trimmed(mut groups: Vec<Group>) -> Body {
    while groups.last().is_some_and(|group| group.0.is_empty()) {
        groups.pop();
    }
    Body(groups)
}

/// Bank data with variable-width groups for the two capability lists.
pub(crate) type BankParameters = (
    u16,
    BankId,
    String,
    u16,
    Group,
    Group,
    Option<u16>,
    Option<u16>,
    Option<u16>,
);

impl TryFrom<BankParameters> for Hibpa3 {
    type Error = ParameterError;

    fn try_from(
        (
            bpd_version,
            bank,
            name,
            max_transactions,
            languages,
            versions,
            max_message_size,
            min_timeout,
            max_timeout,
        ): BankParameters,
    ) -> Result<Self> {
        let value = Self {
            bpd_version,
            bank,
            name,
            max_transactions,
            languages: numbers(&components(languages, 9)?)?,
            versions: numbers(&components(versions, 9)?)?,
            max_message_size,
            min_timeout,
            max_timeout,
        };
        value.validate()?;
        Ok(value)
    }
}

impl Serialize for Hibpa3 {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.validate().map_err(S::Error::custom)?;
        (
            self.bpd_version,
            &self.bank,
            &self.name,
            self.max_transactions,
            fields(self.languages.iter().map(ToString::to_string)),
            fields(self.versions.iter().map(ToString::to_string)),
            self.max_message_size,
            self.min_timeout,
            self.max_timeout,
        )
            .serialize(serializer)
    }
}

/// Fixed user data positions, including optional trailing groups.
pub(crate) type UserParameters = (String, u16, u16, Option<String>, Option<String>);

impl TryFrom<UserParameters> for Hiupa4 {
    type Error = ParameterError;

    fn try_from((user_id, upd_version, usage, name, extension): UserParameters) -> Result<Self> {
        let unlisted = match usage {
            0 => UnlistedTransactions::Forbidden,
            1 => UnlistedTransactions::CheckOnline,
            _ => return Err(ParameterError::Invalid("UPD usage")),
        };
        let value = Self {
            user_id,
            upd_version,
            unlisted,
            name,
            extension,
        };
        value.validate()?;
        Ok(value)
    }
}

impl Serialize for Hiupa4 {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.validate().map_err(S::Error::custom)?;
        let usage: u16 = match self.unlisted {
            UnlistedTransactions::Forbidden => 0,
            UnlistedTransactions::CheckOnline => 1,
        };
        (
            &self.user_id,
            self.upd_version,
            usage,
            &self.name,
            &self.extension,
        )
            .serialize(serializer)
    }
}

/// Encodes one possibly absent scalar group.
fn scalar(value: Option<impl ToString>) -> Group {
    fields(value.into_iter().map(|v| v.to_string()))
}

impl Serialize for Hiupd6 {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.validate().map_err(S::Error::custom)?;
        let account = self
            .account
            .as_ref()
            .map(|a| {
                let mut ids = vec![a.number.clone(), a.subaccount.clone().unwrap_or_default()];
                ids.extend(bank_fields(&a.bank));
                ids
            })
            .unwrap_or_default();
        let mut groups = vec![
            fields(account),
            scalar(self.iban.as_ref()),
            scalar(Some(&self.customer_id)),
            scalar(self.account_type),
            scalar(self.currency.as_ref()),
            scalar(Some(&self.holder)),
            scalar(self.holder2.as_ref()),
            scalar(self.product.as_ref()),
            fields(self.limit.as_ref().map(Limit::fields).unwrap_or_default()),
        ];
        groups.extend(self.permissions.iter().map(|permission| {
            let mut parts = vec![
                permission.transaction.clone(),
                permission.signatures.to_string(),
            ];
            if let Some(limit) = &permission.limit {
                parts.extend(limit.fields());
            }
            fields(parts)
        }));
        if let Some(extension) = &self.extension {
            groups.resize_with(9 + PERMISSIONS, || Group(Vec::new()));
            groups.push(scalar(Some(extension)));
        }
        trimmed(groups).serialize(serializer)
    }
}

/// Accepts the legacy extra IBAN character permitted in Formals E.3.
fn iban(s: String) -> Result<crate::field::Iban> {
    an(&s, 35, "IBAN")?;
    s.chars()
        .take(34)
        .collect::<String>()
        .parse()
        .map_err(|_| ParameterError::Invalid("IBAN"))
}

impl Hiupd6 {
    /// Reads the fixed account positions before the authorized transactions.
    fn prefix(groups: &mut impl Iterator<Item = Group>) -> Result<Self> {
        let mut next = |width| components(groups.next().unwrap_or_default(), width);
        let ids = next(4)?;
        let account = if ids.is_empty() {
            None
        } else {
            Some(NationalAccount {
                number: req(&ids, 0, "account number")?,
                subaccount: opt(&ids, 1),
                bank: bank_id(&ids, 2)?,
            })
        };
        Ok(Self {
            account,
            iban: opt(&next(1)?, 0).map(iban).transpose()?,
            customer_id: req(&next(1)?, 0, "customer ID")?,
            account_type: num(&next(1)?, 0)?,
            currency: opt(&next(1)?, 0)
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| ParameterError::Invalid("currency"))?,
            holder: req(&next(1)?, 0, "account holder")?,
            holder2: opt(&next(1)?, 0),
            product: opt(&next(1)?, 0),
            limit: limit(&next(4)?, 0)?,
            permissions: Vec::new(),
            extension: None,
        })
    }
}

impl TryFrom<Body> for Hiupd6 {
    type Error = ParameterError;

    fn try_from(body: Body) -> Result<Self> {
        check(body.0.len() <= 10 + PERMISSIONS, "account parameters")?;
        let mut groups = body.0.into_iter();
        let mut value = Self::prefix(&mut groups)?;
        for (index, group) in groups.enumerate() {
            if index == PERMISSIONS {
                value.extension = opt(&components(group, 1)?, 0);
            } else {
                let parts = components(group, 6)?;
                if parts.is_empty() {
                    continue;
                }
                check(index == value.permissions.len(), "gap in permissions")?;
                value.permissions.push(Permission {
                    transaction: req(&parts, 0, "transaction")?,
                    signatures: number(&parts, 1)?,
                    limit: limit(&parts, 2)?,
                });
            }
        }
        value.validate()?;
        Ok(value)
    }
}
