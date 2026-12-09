//! Account layouts for TAN registration orders and consumption records.

use super::optional;
use crate::{
    field::{BankId, Bic, CountryCode, Iban},
    security::SecurityError,
    serde::value::Element,
    wire::{
        ParsedSegment,
        writer::{WireText, WriteError},
    },
};

/// Identifies an account by domestic or international credentials.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct Account {
    /// International account number.
    pub iban: Option<Iban>,
    /// International bank identifier.
    pub bic: Option<Bic>,
    /// Domestic account number.
    pub number: Option<String>,
    /// Domestic subaccount identifier.
    pub subaccount: Option<String>,
    /// Institution servicing the domestic account.
    pub bank: Option<BankId>,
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
            (self.iban.as_ref().map(Iban::as_str), 34),
            (self.bic.as_ref().map(Bic::as_str), 11),
            (self.number.as_deref(), 30),
            (self.subaccount.as_deref(), 30),
            (self.bank.as_ref().map(|b| b.country.as_str()), 3),
            (self.bank.as_ref().and_then(|b| b.code.as_deref()), 30),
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
            || self.number.is_some() != self.bank.is_some()
            || self.number.is_none() && self.subaccount.is_some()
            || self.iban.is_none() && self.number.is_none()
            || layout == Layout::Domestic && self.iban.is_some()
            || self
                .bank
                .as_ref()
                .is_some_and(|b| b.country == CountryCode::GERMANY && b.code.is_none())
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
        let width = s
            .deg(g)
            .map_or(0, |group| group.0.len().saturating_sub(start));
        Self::from_fields(layout, width, |i, max| optional(s, g, start + i, max))
    }

    /// Reads an account from its positional serde elements.
    pub(super) fn from_elements(
        fields: &[Element],
        layout: Layout,
    ) -> Result<Option<Self>, SecurityError> {
        Self::from_fields(layout, fields.len(), |i, max| match fields.get(i) {
            None | Some(Element::Omitted) => Ok(None),
            Some(Element::Text(s))
                if s.trim_matches(' ') == s && WireText::an_required(s, max, "account").is_ok() =>
            {
                Ok(Some(s.clone()))
            }
            _ => Err(SecurityError::Field("account")),
        })
    }

    /// Applies account dependency and completeness rules to either field source.
    fn from_fields(
        layout: Layout,
        width: usize,
        field: impl Fn(usize, usize) -> Result<Option<String>, SecurityError>,
    ) -> Result<Option<Self>, SecurityError> {
        let (iban, bic, d) = if layout == Layout::Domestic {
            (None, None, 0)
        } else {
            (field(0, 34)?, field(1, 11)?, 2)
        };
        let bank = match (field(d + 2, 3)?, field(d + 3, 30)?) {
            (Some(country), code) => Some(BankId {
                country: country
                    .parse()
                    .map_err(|_| SecurityError::Field("country"))?,
                code,
            }),
            (None, None) => None,
            (None, Some(_)) => return Err(SecurityError::Field("country")),
        };
        let account = Self {
            iban: iban
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| SecurityError::Field("IBAN"))?,
            bic: bic
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| SecurityError::Field("BIC"))?,
            number: field(d, 30)?,
            subaccount: field(d + 1, 30)?,
            bank,
        };
        if account == Self::default() && (layout == Layout::Embedded || width == 0) {
            return Ok(None);
        }
        if (layout == Layout::Embedded || account.bank.is_some()) && width <= d + 3 {
            return Err(SecurityError::Field("incomplete nested account"));
        }
        account
            .validate(layout)
            .map_err(|_| SecurityError::Field("account"))?;
        Ok(Some(account))
    }
}
