//! SEPA credit transfers, inventories and status reports.

use std::collections::HashSet;

use crate::{
    client::{Client, Error, capabilities::AccountId},
    dialog::request::ResponseSegments,
    field::schema::layouts::KontoverbindungInternationalV1,
    segments::hi::{Hispas1, Hispas2, Hispas3},
    transport::Transport,
};

pub mod files;
#[cfg(test)]
mod flow;
pub mod inventory;
mod recall;
pub mod reports;
pub mod standing;
pub mod transfers;
pub(crate) mod verification;

impl<T: Transport> Client<T> {
    /// Reads the account selector policy and global formats of the bank.
    fn sepa_policy_for_payments(&self) -> Result<(bool, Vec<String>), Error> {
        let seg = self
            .capabilities()
            .parameters("HISPAS")
            .filter(|s| matches!(s.version(), 1..=3))
            .max_by_key(|s| s.version())
            .ok_or(Error::Unsupported("no global SEPA formats"))?;
        macro_rules! fields {
            ($layout:ty) => {{
                let p = seg
                    .decode_as::<$layout>()
                    .map_err(Error::Decode)?
                    .parameter_sepakontoverbindung_anfordern;
                (
                    p.einzelkontenabruf_erlaubt,
                    p.unterstuetzte_sepadatenformate,
                )
            }};
        }
        Ok(match seg.version() {
            3 => fields!(Hispas3),
            2 => fields!(Hispas2),
            _ => fields!(Hispas1),
        })
    }

    /// Reads global formats when the operation does not override them.
    fn pain_formats(&self) -> Result<Vec<String>, Error> {
        let (_, formats) = self.sepa_policy_for_payments()?;
        if formats.is_empty() {
            return Err(Error::Unsupported("empty global SEPA formats"));
        }
        Ok(formats)
    }

    /// Resolves the selected UPD account to its bank-confirmed SEPA identifiers.
    pub(crate) async fn payment_account(
        &mut self,
        id: &AccountId,
    ) -> Result<KontoverbindungInternationalV1, Error> {
        let caps = self.capabilities();
        let row = caps.account(id)?;
        if row.permissions.iter().any(|p| p.transaction == "HKSPA") {
            caps.check_account(id, "HKSPA")?;
        } else if !caps.general_listed("HKSPA") {
            return Err(Error::Unsupported(
                "HKSPA not listed for the selected account",
            ));
        }
        let national = row.account.clone();
        let iban = row.iban.clone();
        let individual = national.is_some() && self.sepa_policy_for_payments()?.0;
        let selected = if individual {
            std::slice::from_ref(id)
        } else {
            &[]
        };
        let mut entries = self
            .sepa_account_details(selected)
            .await?
            .into_iter()
            .filter(|row| {
                row.kontoverwendung_sepa
                    && iban.as_ref().is_none_or(|i| row.iban.as_ref() == Some(i))
                    && national.as_ref().is_none_or(|n| {
                        row.konto_depotnummer == n.number
                            && row.unterkontomerkmal == n.subaccount
                            && row.kreditinstitutskennung == n.bank
                    })
            });
        let entry = entries
            .next()
            .ok_or(Error::Unsupported("no matching SEPA account"))?;
        if entries.next().is_some() || (national.is_none() && iban.is_none()) {
            return Err(Error::Protocol("ambiguous SEPA account"));
        }
        if entry.iban.is_none() || entry.bic.is_none() {
            return Err(Error::Unsupported(
                "missing international account identifiers",
            ));
        }
        Ok(KontoverbindungInternationalV1 {
            iban: entry.iban,
            bic: entry.bic,
            konto_depotnummer: None,
            unterkontomerkmal: None,
            kreditinstitutskennung: None,
        })
    }
}

/// Tracks continuation points during one logical inventory request.
#[derive(Default)]
struct Pages {
    /// Bank-issued cursors already sent or about to be sent.
    seen: HashSet<String>,
    /// Conservative running allowance for data fields and record allocations.
    retained: usize,
}

impl Pages {
    /// Reads the correlated continuation signal, rejecting loops and ambiguity.
    fn next(&mut self, response: &ResponseSegments) -> Result<Option<String>, Error> {
        if response
            .codes
            .iter()
            .any(|c| matches!(c.message.code(), "3000" | "3001"))
        {
            return Err(Error::Protocol("bank did not complete payment inventory"));
        }
        for seg in &response.data {
            self.retained = self.retained.saturating_add(256);
            for group in (0..).map_while(|i| seg.deg(i)) {
                self.retained = self.retained.saturating_add(64);
                for field in group {
                    self.retained = self.retained.saturating_add(64).saturating_add(field.len());
                }
            }
            if self.retained > 64 * 1024 * 1024 {
                return Err(Error::Unsupported(
                    "payment inventory exceeds collection limit",
                ));
            }
        }
        super::pages::next(response, &mut self.seen, 1024)
    }
}

#[cfg(test)]
mod tests {
    use super::Pages;
    use crate::{
        dialog::request::{ResponseCode, ResponseSegments},
        parse_message,
    };

    /// A valid data row is not evidence that the bank returned the complete set.
    #[test]
    fn partial_feedback_and_excessive_inventory_are_not_normal_completion() {
        let mut reply = ResponseSegments {
            data: parse_message(b"HICMB:4:1:3+DE123+id'").expect("framed page"),
            codes: vec![ResponseCode::new("3000".into(), "partial".into())],
        };
        let mut pages = Pages::default();
        assert!(pages.next(&reply).is_err());
        reply.codes.clear();
        pages.retained = 64 * 1024 * 1024 - 1;
        assert!(pages.next(&reply).is_err());
    }
}
