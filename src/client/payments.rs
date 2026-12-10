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
    /// Reads global formats when the operation does not override them.
    fn pain_formats(&self) -> Result<Vec<String>, Error> {
        let seg = self
            .capabilities()
            .parameters("HISPAS")
            .filter(|s| matches!(s.version(), 1..=3))
            .max_by_key(|s| s.version())
            .ok_or(Error::Unsupported("no global SEPA formats"))?;
        macro_rules! fields {
            ($layout:ty) => {
                seg.decode_as::<$layout>()
                    .map_err(Error::Decode)?
                    .parameter_sepakontoverbindung_anfordern
                    .unterstuetzte_sepadatenformate
            };
        }
        let formats = match seg.version() {
            3 => fields!(Hispas3),
            2 => fields!(Hispas2),
            _ => fields!(Hispas1),
        };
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
        let entry = self
            .discover_account_identifiers(id)
            .await?
            .ok_or(Error::Unsupported(
                "HKSPA not listed for the selected account",
            ))?;
        if !entry.kontoverwendung_sepa {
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
