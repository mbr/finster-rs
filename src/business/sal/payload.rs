//! Positional Serde layouts for balance enquiries and reports.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};

use super::{
    Account, Amount, Balance, CurrencyCode, Error, Group, Hisal6, Hisal7, Hisal8, Hisals8,
    JobParameters, NationalAccount, Report, Side, Timestamp, date, date_field, national_fields,
    stamp_fields, validate_national, validate_text,
};
use crate::{
    field::job::SecurityClass,
    serde::value::{Element, Group as PhysicalGroup},
    wire::writer::WriteError,
};

impl Account {
    /// Constructs account identifiers from a physical KTI group.
    pub(crate) fn from_kti_group(group: PhysicalGroup) -> Result<Self, Error> {
        if group.0.len() > 6 {
            return Err(Error::Invalid("KTI width"));
        }
        let mut positions = [const { None }; 6];
        for (slot, element) in positions.iter_mut().zip(group.0) {
            match element {
                Element::Text(s) => {
                    validate_text(&s, 35)?;
                    *slot = Some(s);
                }
                Element::Omitted => (),
                Element::Binary(_) => return Err(Error::Invalid("binary account identifier")),
            }
        }
        Self::decode(positions)
    }

    /// Returns canonical physical KTI positions for variable-width layouts.
    pub(crate) fn to_kti_group(&self) -> Result<PhysicalGroup, Error> {
        let positions = self.encode()?;
        let width = positions
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        Ok(PhysicalGroup(
            positions
                .into_iter()
                .take(width)
                .map(|p| p.map_or(Element::Omitted, Element::Text))
                .collect(),
        ))
    }
}

/// Positional text elements with explicit interior omissions.
type Fields<const N: usize> = [Option<String>; N];

/// Converts a fixed-width Serde group for the shared SAL field validators.
fn group<const N: usize>(fields: Fields<N>) -> Group {
    Group(fields.into_iter().map(Option::unwrap_or_default).collect())
}

/// Represents empty positional fields as omissions, not zero-length strings.
fn fields<const N: usize>(values: [String; N]) -> Fields<N> {
    values.map(|s| (!s.is_empty()).then_some(s))
}

/// Selects the account group's arity from the segment version.
pub(super) trait AccountLayout: Sized {
    /// Fixed positional fields on the wire.
    type Wire: DeserializeOwned + Serialize;
    /// Builds validated account identifiers from their positions.
    fn decode(value: Self::Wire) -> Result<Self, Error>;
    /// Returns validated account positions.
    fn encode(&self) -> Result<Self::Wire, Error>;
}

impl AccountLayout for NationalAccount {
    type Wire = Fields<4>;
    fn decode(value: Self::Wire) -> Result<Self, Error> {
        group(value).national(0)
    }
    fn encode(&self) -> Result<Self::Wire, Error> {
        validate_national(self)?;
        Ok(fields(national_fields(self)))
    }
}

impl AccountLayout for Account {
    type Wire = Fields<6>;
    fn decode(value: Self::Wire) -> Result<Self, Error> {
        group(value).kti()
    }
    fn encode(&self) -> Result<Self::Wire, Error> {
        let mut positions = [const { None }; 6];
        if let Some(i) = self.international() {
            positions[0] = Some(i.iban.to_string());
            positions[1] = Some(i.bic.to_string());
        }
        if let Some(n) = self.national() {
            for (slot, field) in positions[2..].iter_mut().zip(n.encode()?) {
                *slot = field;
            }
        }
        Ok(positions)
    }
}

impl Serialize for Account {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        account::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for Account {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        account::deserialize(d)
    }
}

/// Serde field adapter for version-specific account groups.
pub(super) mod account {
    use super::{AccountLayout, Deserialize, Deserializer, Serialize, Serializer};
    /// Serializes the account's fixed positions.
    pub(in super::super) fn serialize<A: AccountLayout, S: Serializer>(
        a: &A,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        a.encode()
            .map_err(::serde::ser::Error::custom)?
            .serialize(s)
    }
    /// Decodes and validates the identifiers in the group.
    pub(in super::super) fn deserialize<'de, A: AccountLayout, D: Deserializer<'de>>(
        d: D,
    ) -> Result<A, D::Error> {
        A::decode(A::Wire::deserialize(d)?).map_err(::serde::de::Error::custom)
    }
}

/// Generates a bidirectionally checked optional scalar adapter.
macro_rules! optional {
    ($module:ident, $ty:ty, $check:expr) => {
        /// Validates the optional enquiry field in either direction.
        pub(super) mod $module {
            use super::{Deserialize, Deserializer, Error, Serialize, Serializer};
            /// Checks a present enquiry field.
            fn check(value: &$ty) -> Result<(), Error> {
                ($check)(value)
            }
            /// Serializes a bounded value.
            pub(in super::super) fn serialize<S: Serializer>(
                value: &Option<$ty>,
                s: S,
            ) -> Result<S::Ok, S::Error> {
                value
                    .as_ref()
                    .map(check)
                    .transpose()
                    .map_err(::serde::ser::Error::custom)?;
                value.serialize(s)
            }
            /// Deserializes a bounded value.
            pub(in super::super) fn deserialize<'de, D: Deserializer<'de>>(
                d: D,
            ) -> Result<Option<$ty>, D::Error> {
                let value = Option::deserialize(d)?;
                value
                    .as_ref()
                    .map(check)
                    .transpose()
                    .map_err(::serde::de::Error::custom)?;
                Ok(value)
            }
        }
    };
}
optional!(limit, u16, |n: &u16| (1..=9999)
    .contains(n)
    .then_some(())
    .ok_or(Error::Invalid("SAL max entries")));
optional!(token, String, |s: &String| super::validate_text(s, 35));

/// Returns the indicator, magnitude, currency and timestamp fields.
fn balance(b: &Balance) -> Result<Fields<5>, Error> {
    let side = match b.side {
        Side::Credit => "C",
        Side::Debit => "D",
    };
    let [date, time] = stamp_fields(&b.as_of)?;
    Ok(fields([
        side.into(),
        b.amount.value.to_string(),
        b.amount.currency.to_string(),
        date,
        time,
    ]))
}

/// Returns adjacent local date and time fields.
fn stamp(t: &Timestamp) -> Result<Fields<2>, Error> {
    stamp_fields(t).map(fields)
}

/// Implements the fixed group sequence of an account balance report.
macro_rules! report {
    ($ty:ty, $account:ty $(, $attach:ident : $extra:ty)?) => {
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let r = &self.report;
                let wire = (|| -> Result<_, Error> {
                    r.validate(report!(@attachment self $(, $attach)?))?;
                    Ok((
                        self.account.encode()?, &r.product, r.currency, balance(&r.booked)?,
                        r.pending.as_ref().map(balance).transpose()?, r.credit_line, r.available,
                        r.used, r.overdraft, r.posted.as_ref().map(stamp).transpose()?,
                        r.due.map(date_field).transpose()?, $(self.$attach,)?
                    ))
                })().map_err(::serde::ser::Error::custom)?;
                wire.serialize(s)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                type Layout = (
                    <$account as AccountLayout>::Wire, String, CurrencyCode, Fields<5>,
                    Option<Fields<5>>, Option<Amount>, Option<Amount>, Option<Amount>,
                    Option<Amount>, Option<Fields<2>>, Option<String>, $($extra,)?
                );
                let (account, product, currency, booked, pending, credit_line, available,
                    used, overdraft, posted, due, $($attach,)?) = Layout::deserialize(d)?;
                (|| -> Result<_, Error> {
                    let report = Report {
                        product, currency, booked: group(booked).balance(currency)?,
                        pending: pending.map(|f| group(f).balance(currency)).transpose()?,
                        credit_line, available, used, overdraft,
                        posted: posted.map(|f| group(f).stamp(0)).transpose()?,
                        due: due.as_deref().map(date).transpose()?,
                    };
                    let value = Self { account: <$account>::decode(account)?, report, $($attach,)? };
                    value.report.validate(report!(@attachment value $(, $attach)?))?;
                    Ok(value)
                })().map_err(::serde::de::Error::custom)
            }
        }
    };
    (@attachment $s:ident) => { None };
    (@attachment $s:ident, $field:ident) => { $s.$field.as_ref() };
}
report!(Hisal6, NationalAccount);
report!(Hisal7, Account);
report!(Hisal8, Account, attachable: Option<Amount>);

/// Job limits followed by the entry-count permission introduced in version 8.
pub(super) type Parameters = (u16, u8, SecurityClass, bool);

impl From<Hisals8> for Parameters {
    fn from(value: Hisals8) -> Self {
        let (orders, signatures, class) = value.job.into();
        (orders, signatures, class, value.entry_count_allowed)
    }
}

impl TryFrom<Parameters> for Hisals8 {
    type Error = WriteError;

    fn try_from(
        (orders, signatures, class, entry_count_allowed): Parameters,
    ) -> Result<Self, Self::Error> {
        Ok(Self {
            job: JobParameters::new(orders, signatures, class)?,
            entry_count_allowed,
        })
    }
}
