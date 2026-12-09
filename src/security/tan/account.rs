//! International account group shared by PIN/TAN business segments.

use sec::Secret;

use super::Account;
use crate::{
    field::CountryCode,
    security::SecurityError,
    serde::value::{Element, Group},
    wire::writer::WireText,
};

impl Account {
    /// Reads a present `kti` group, retaining interior omissions.
    pub(crate) fn from_group(group: &Group) -> Result<Self, SecurityError> {
        if !(1..=6).contains(&group.0.len()) {
            return Err(SecurityError::Field("kti"));
        }
        let field = |i: usize| match group.0.get(i) {
            None | Some(Element::Omitted) => Ok(None),
            Some(Element::Text(s)) if s.trim_matches(' ') == s => Ok(Some(Secret::new(s.clone()))),
            _ => Err(SecurityError::Field("kti")),
        };
        let account = Self {
            iban: field(0)?,
            bic: field(1)?,
            account: field(2)?,
            subaccount: field(3)?,
            country: field(4)?,
            bank: field(5)?,
        };
        account.validate()?;
        Ok(account)
    }

    /// Builds a canonical `kti` group, normalizing `an` padding on output.
    pub(crate) fn to_group(&self) -> Result<Group, SecurityError> {
        self.validate()?;
        Ok(Group(
            self.populated_prefix()
                .map(|field| match field {
                    Some(v) => Element::Text(v.reveal().trim_matches(' ').to_owned()),
                    None => Element::Omitted,
                })
                .collect(),
        ))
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

    /// Iterates all positions up to and including the last present field.
    fn populated_prefix(&self) -> impl Iterator<Item = &Option<Secret<String>>> {
        let fields = self.fields();
        let end = fields
            .iter()
            .rposition(|(v, _)| v.is_some())
            .map_or(0, |i| i + 1);
        fields.into_iter().take(end).map(|(field, _)| field)
    }
}

#[cfg(test)]
mod tests {
    use super::Account;
    use crate::{
        parse_message,
        serde::{de::from_body, ser::to_body, value::Body},
    };

    /// Checks account dependencies, framing, and canonical field positions.
    #[test]
    fn account_group_checks_layout() {
        for (fields, valid) in [
            ("IBAN:BIC", true),
            ("::A?+B::280:BANK", true),
            ("IBAN", false),
            ("IBAN:@0@", false),
            (" IBAN:BIC", false),
            ("::A::XX", false),
            ("IBAN:BIC:::::extra", false),
        ] {
            let segments =
                parse_message(format!("HKTAN:1:7+{fields}'").as_bytes()).expect("parse fixture");
            let segment = &segments[0];
            let Body(groups) = from_body(segment).expect("physical body");
            let account = Account::from_group(&groups[0]);
            assert_eq!(account.is_ok(), valid);
            if valid {
                let account = account.expect("valid account");
                let encoded = Body(vec![account.to_group().expect("valid account group")]);
                assert_eq!(
                    to_body(&encoded).expect("encode body"),
                    format!("+{fields}").as_bytes()
                );
            }
        }
    }
}
