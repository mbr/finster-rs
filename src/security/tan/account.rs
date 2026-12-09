//! International account group shared by PIN/TAN business segments.

use sec::Secret;

use super::{Account, SecurityError};
use crate::{
    field::CountryCode,
    security::{shape, text},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WireText},
    },
};

impl Account {
    /// Decodes a `kti` group; an omitted group denotes no account.
    pub(crate) fn decode(s: &ParsedSegment, g: usize) -> Result<Option<Self>, SecurityError> {
        if s.de(g, 0).is_none() {
            return Ok(None);
        }
        shape(s, g, 1, 6)?;
        let field = |d, max| {
            if s.de(g, d).is_none_or(<[u8]>::is_empty) && !s.is_binary(g, d) {
                Ok(None)
            } else {
                text(s, g, d, max).map(|v| Some(Secret::new(v)))
            }
        };
        let account = Self {
            iban: field(0, 34)?,
            bic: field(1, 11)?,
            account: field(2, 30)?,
            subaccount: field(3, 30)?,
            country: field(4, 3)?,
            bank: field(5, 30)?,
        };
        account.validate()?;
        Ok(Some(account))
    }

    /// Returns wire-order fields with their maximum Latin-1 lengths.
    fn fields(&self) -> [(&Option<Secret<String>>, usize); 6] {
        [
            (&self.iban, 34),
            (&self.bic, 11),
            (&self.account, 30),
            (&self.subaccount, 30),
            (&self.country, 3),
            (&self.bank, 30),
        ]
    }

    /// Checks the international pair and the national `kik` dependencies.
    pub(crate) fn validate(&self) -> Result<(), SecurityError> {
        if (self.iban.is_none() && self.account.is_none())
            || self.iban.is_some() != self.bic.is_some()
            || self.account.is_some() != self.country.is_some()
            || (self.account.is_none() && (self.subaccount.is_some() || self.bank.is_some()))
            || self
                .country
                .as_ref()
                .is_some_and(|s| s.reveal().parse::<CountryCode>().is_err())
        {
            return Err(SecurityError::Field("kti"));
        }
        for (v, max) in self.fields() {
            if let Some(v) = v {
                WireText::an_required(v.reveal(), max, "kti")?;
            }
        }
        Ok(())
    }

    /// Appends a complete validated `kti` group, omitting trailing blanks.
    pub(crate) fn write(&self, out: &mut SegmentWriter<'_>) -> Result<(), SecurityError> {
        self.validate()?;
        let fields = self.fields();
        let end = fields
            .iter()
            .rposition(|(v, _)| v.is_some())
            .map_or(0, |i| i + 1);
        let mut group = out.deg();
        for (field, _) in &fields[..end] {
            group.de(WireText::an(
                field.as_ref().map_or("", |v| v.reveal().as_str()),
            )?);
        }
        Ok(())
    }
}
