//! Account layouts for TAN registration orders and consumption records.

use super::optional;
use crate::{
    security::SecurityError,
    wire::{
        ParsedSegment,
        writer::{WireText, WriteError},
    },
};

/// Identifies an account by domestic or international credentials.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct Account {
    /// International account number.
    pub iban: Option<String>,
    /// International bank identifier.
    pub bic: Option<String>,
    /// Domestic account number.
    pub number: Option<String>,
    /// Domestic subaccount identifier.
    pub subaccount: Option<String>,
    /// Three-digit ISO country code of the domestic bank.
    pub country: Option<String>,
    /// Domestic bank identifier, where applicable.
    pub bank: Option<String>,
}

/// Selects the account's wire positions and context-specific requirements.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Layout {
    /// Domestic account group in generator registration.
    Domestic,
    /// International account group in generator registration.
    International,
    /// Fixed-width international account nested in a consumption record.
    Embedded,
}

impl Account {
    /// Returns the ordered fields and their unescaped Latin-1 length limits.
    pub(super) fn fields(&self, layout: Layout) -> impl Iterator<Item = (Option<&str>, usize)> {
        [
            (self.iban.as_deref(), 34),
            (self.bic.as_deref(), 11),
            (self.number.as_deref(), 30),
            (self.subaccount.as_deref(), 30),
            (self.country.as_deref(), 3),
            (self.bank.as_deref(), 30),
        ]
        .into_iter()
        .take(
            if layout == Layout::International && self.number.is_none() {
                2
            } else {
                6
            },
        )
        .skip(if layout == Layout::Domestic { 2 } else { 0 })
    }

    /// Checks identifier dependencies and the applicable registration rules.
    pub(super) fn validate(&self, layout: Layout) -> Result<(), WriteError> {
        if self.iban.is_some() != self.bic.is_some()
            || self.number.is_some() != self.country.is_some()
            || self.number.is_none() && (self.subaccount.is_some() || self.bank.is_some())
            || self.iban.is_none() && self.number.is_none()
            || layout == Layout::Domestic && self.iban.is_some()
            || self
                .country
                .as_ref()
                .is_some_and(|c| c.len() != 3 || !c.bytes().all(|b| b.is_ascii_digit()))
            || self.country.as_deref() == Some("280") && self.bank.is_none()
        {
            return Err(WriteError::InvalidField("account"));
        }
        for (value, max) in self.fields(layout) {
            if let Some(value) = value {
                if value.trim_matches(' ') != value {
                    return Err(WriteError::InvalidField("account"));
                }
                WireText::an_required(value, max, "account")?;
            }
        }
        Ok(())
    }

    /// Reads an optional account, keeping embedded fields at their fixed offsets.
    pub(super) fn decode(
        s: &ParsedSegment,
        g: usize,
        start: usize,
        layout: Layout,
    ) -> Result<Option<Self>, SecurityError> {
        let (iban, bic, d) = if layout == Layout::Domestic {
            (None, None, start)
        } else {
            (
                optional(s, g, start, 34)?,
                optional(s, g, start + 1, 11)?,
                start + 2,
            )
        };
        let account = Self {
            iban,
            bic,
            number: optional(s, g, d, 30)?,
            subaccount: optional(s, g, d + 1, 30)?,
            country: optional(s, g, d + 2, 3)?,
            bank: optional(s, g, d + 3, 30)?,
        };
        if account == Self::default() && (layout == Layout::Embedded || s.de(g, start).is_none()) {
            return Ok(None);
        }
        if (layout == Layout::Embedded || account.country.is_some()) && s.de(g, d + 3).is_none() {
            return Err(SecurityError::Field("incomplete nested account"));
        }
        account
            .validate(layout)
            .map_err(|_| SecurityError::Field("account"))?;
        Ok(Some(account))
    }
}
