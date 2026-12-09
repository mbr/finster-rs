//! Positional account groups for the shared `kik` and domestic account layouts.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::{BankId, NationalAccount};
use crate::wire::writer::{WireText, WriteError};

/// Checks the common `an ..30` representation without applying bank policy.
fn check_text(value: &str) -> Result<(), WriteError> {
    if value.trim_matches(' ') != value {
        return Err(WriteError::InvalidField("account field padding"));
    }
    WireText::an_required(value, 30, "account field").map(|_| ())
}

impl BankId {
    /// Checks the optional national identifier, not country-specific profiles.
    fn check_fields(&self) -> Result<(), WriteError> {
        self.code.as_deref().map_or(Ok(()), check_text)
    }
}

impl Serialize for BankId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.check_fields().map_err(ser::Error::custom)?;
        (self.country, &self.code).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for BankId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (country, code) = Deserialize::deserialize(deserializer)?;
        let bank = Self { country, code };
        bank.check_fields().map_err(de::Error::custom)?;
        Ok(bank)
    }
}

impl NationalAccount {
    /// Checks the national account fields and embedded institution.
    fn check_fields(&self) -> Result<(), WriteError> {
        check_text(&self.number)?;
        self.subaccount.as_deref().map_or(Ok(()), check_text)?;
        self.bank.check_fields()
    }
}

impl Serialize for NationalAccount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.check_fields().map_err(ser::Error::custom)?;
        (
            &self.number,
            &self.subaccount,
            self.bank.country,
            &self.bank.code,
        )
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for NationalAccount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (number, subaccount, country, code) = Deserialize::deserialize(deserializer)?;
        let account = Self {
            number,
            subaccount,
            bank: BankId { country, code },
        };
        account.check_fields().map_err(de::Error::custom)?;
        Ok(account)
    }
}
