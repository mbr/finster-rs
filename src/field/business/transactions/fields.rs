//! Positional Serde adapters for transaction fields.

use jiff::civil::Date;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::{Account, Inquiry, PeriodInquiry};
use crate::{serde::Error, wire::writer::WireText};

/// Validates the transaction field's upper bound before writing or after reading.
pub(super) struct Bounded<const MAX: usize>;

/// Checks a scalar against a layout-specific maximum.
pub(super) trait Check {
    /// Rejects values outside the field's domain.
    fn check(&self, max: usize) -> Result<(), Error>;
}

impl Check for String {
    fn check(&self, max: usize) -> Result<(), Error> {
        if !(1..=max).contains(&self.chars().count()) || self.trim_matches(' ') != self {
            return Err(Error::Invalid("invalid text length or padding"));
        }
        WireText::an(self)
            .map(|_| ())
            .map_err(|_| Error::Invalid("invalid text repertoire"))
    }
}

impl Check for u16 {
    fn check(&self, max: usize) -> Result<(), Error> {
        if (1..=max).contains(&usize::from(*self)) {
            Ok(())
        } else {
            Err(Error::Invalid("invalid maximum entry count"))
        }
    }
}

impl<T: Check> Check for Option<T> {
    fn check(&self, max: usize) -> Result<(), Error> {
        self.as_ref().map_or(Ok(()), |v| v.check(max))
    }
}

impl<const MAX: usize> Bounded<MAX> {
    /// Emits a checked scalar or omission.
    pub(super) fn serialize<T: Check + Serialize, S: Serializer>(
        value: &T,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        value.check(MAX).map_err(ser::Error::custom)?;
        value.serialize(s)
    }

    /// Reads a scalar or omission and applies the layout's bound.
    pub(super) fn deserialize<'de, T: Check + Deserialize<'de>, D: Deserializer<'de>>(
        d: D,
    ) -> Result<T, D::Error> {
        let value = T::deserialize(d)?;
        value.check(MAX).map_err(de::Error::custom)?;
        Ok(value)
    }
}

/// Converts an optional FinTS date to or from a civil date.
mod date {
    use super::{Date, Deserialize, Deserializer, Serialize, Serializer, de, ser};

    /// Emits a calendar date with a four-digit year.
    pub(super) fn serialize<S: Serializer>(value: &Option<Date>, s: S) -> Result<S::Ok, S::Error> {
        if value.is_some_and(|date| date.year() < 0) {
            return Err(ser::Error::custom("negative inquiry year"));
        }
        value
            .map(|date| date.strftime("%Y%m%d").to_string())
            .serialize(s)
    }

    /// Rejects invalid calendar dates and noncanonical date syntax.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Date>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| {
                if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(de::Error::custom("expected YYYYMMDD"));
                }
                Date::strptime("%Y%m%d", s).map_err(|_| de::Error::custom("invalid inquiry date"))
            })
            .transpose()
    }
}

/// Places the period between selection and paging on the wire.
#[derive(Deserialize, Serialize)]
pub(super) struct PeriodFields {
    /// Account identification group.
    account: Account,
    /// All-accounts indicator.
    all_accounts: bool,
    /// Inclusive lower date bound.
    #[serde(with = "date")]
    start: Option<Date>,
    /// Inclusive upper date bound.
    #[serde(with = "date")]
    end: Option<Date>,
    /// Positive paging limit.
    #[serde(with = "Bounded::<9999>")]
    max_entries: Option<u16>,
    /// Paging token.
    #[serde(with = "Bounded::<35>")]
    continuation: Option<String>,
}

impl From<PeriodInquiry> for PeriodFields {
    fn from(value: PeriodInquiry) -> Self {
        let Inquiry {
            account,
            all_accounts,
            max_entries,
            continuation,
        } = value.inquiry;
        Self {
            account,
            all_accounts,
            start: value.start,
            end: value.end,
            max_entries,
            continuation,
        }
    }
}

impl From<PeriodFields> for PeriodInquiry {
    fn from(value: PeriodFields) -> Self {
        let PeriodFields {
            account,
            all_accounts,
            start,
            end,
            max_entries,
            continuation,
        } = value;
        Self {
            inquiry: Inquiry {
                account,
                all_accounts,
                max_entries,
                continuation,
            },
            start,
            end,
        }
    }
}
