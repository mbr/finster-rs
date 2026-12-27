//! Account information, turnover reports and electronic statements.
//!
//! [`Client::transactions`](super::Client::transactions) returns turnover data
//! for an account and period; it does not parse the inner SWIFT or ISO 20022
//! documents. [`Client::list_statements`](super::Client::list_statements)
//! instead lists statements issued by the bank. Download those separately
//! with [`Client::download_statements`](super::Client::download_statements),
//! storing the delivered contents before allowing a bank receipt to be sent.
//! [`Client::enroll_statements`](super::Client::enroll_statements)
//! applies to switch the account from paper to electronic statements.

use std::collections::HashSet;

use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, PermissionStatus},
    },
    dialog::request::ResponseSegments,
    field::{
        NationalAccount,
        business::sal::{Account, International},
        schema::layouts::KontoverbindungInternationalV1,
    },
    segments::{SegmentPayload, hi::Hiupd6},
    transport::Transport,
};

pub mod documents;
pub mod enrollment;
pub mod information;
#[cfg(test)]
mod replay;
pub mod turnover;

impl<T: Transport> Client<T> {
    /// Preflights the declaration or receipt bound to this account operation.
    fn statement_followup(
        &self,
        account: &AccountId,
        job: &'static str,
        parameter: &'static str,
    ) -> Result<(), Error> {
        let caps = self.capabilities();
        let account_listed = matches!(
            caps.account_permission(account, job)?,
            PermissionStatus::Listed(_)
        );
        if caps.general_listed(job) {
            caps.check_general(job)?;
        }
        if account_listed || !caps.general_listed(job) {
            caps.check_account(account, job)?;
        }
        caps.negotiate_bank(parameter, &[1])?;
        self.preflight_authorization(job)
    }
}

/// Tracks continuation points within one retrieval in the same dialog.
#[derive(Default)]
struct Pages {
    /// Bank-issued cursors already followed for this query.
    seen: HashSet<String>,
    /// Total decoded payload bytes and structural overhead across all pages.
    size: usize,
}

impl Pages {
    /// Returns only an unambiguous, bounded continuation point from `3040`.
    fn next(&mut self, response: &ResponseSegments) -> Result<Option<String>, Error> {
        if response.codes.iter().any(|c| c.message.code() == "3000") {
            return Err(Error::Protocol(
                "partial statement response cannot be continued",
            ));
        }
        for segment in &response.data {
            self.size = self.size.saturating_add(size_of_val(segment));
            for group in (0..).map_while(|i| segment.deg(i)) {
                self.size = self.size.saturating_add(size_of::<Vec<Vec<u8>>>());
                for field in group {
                    self.size = self
                        .size
                        .saturating_add(size_of_val(field))
                        .saturating_add(field.len());
                }
            }
        }
        if self.size > 64 * 1024 * 1024 {
            return Err(Error::Protocol(
                "statement retrieval exceeds the size limit",
            ));
        }
        let next = super::pages::next(response, &mut self.seen, 4096)?;
        if next.is_some() && has_no_entries(response) {
            return Err(Error::Protocol("continuation for empty statement result"));
        }
        Ok(next)
    }
}

/// Identifies explicit no-entries feedback, independent of document presence.
fn has_no_entries(response: &ResponseSegments) -> bool {
    response.codes.iter().any(|c| c.message.code() == "3010")
}

/// Decodes the complete data set for a single already-correlated order.
fn records<P: SegmentPayload>(response: &ResponseSegments) -> Result<Vec<P>, Error> {
    match (response.data.is_empty(), has_no_entries(response)) {
        (true, false) => return Err(Error::Protocol("missing statement data")),
        // Period statements can carry balances without any bookings.
        (false, true) if !matches!((P::TYPE, P::VERSION), ("HICAZ", 1) | ("HIKAZ", 5..=7)) => {
            return Err(Error::Protocol("contradictory statement data"));
        }
        _ => (),
    }
    response
        .data
        .iter()
        .map(|s| s.decode_as().map_err(Error::Decode))
        .collect()
}

/// Returns the exact domestic identifiers associated with the selected account.
fn national(upd: &Hiupd6) -> Result<NationalAccount, Error> {
    upd.account
        .clone()
        .ok_or(Error::Unsupported("account has no national identifiers"))
}

/// Keeps all account identifiers unchanged on continuation requests.
fn copy_kti(account: &KontoverbindungInternationalV1) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: account.iban.clone(),
        bic: account.bic.clone(),
        konto_depotnummer: account.konto_depotnummer.clone(),
        unterkontomerkmal: account.unterkontomerkmal.clone(),
        kreditinstitutskennung: account.kreditinstitutskennung.clone(),
    }
}

/// Converts a validated statement account into the turnover inquiry layout.
pub(super) fn inquiry_account(account: &KontoverbindungInternationalV1) -> Result<Account, Error> {
    let international = match (&account.iban, &account.bic) {
        (Some(iban), Some(bic)) => Some(International {
            iban: iban.clone(),
            bic: bic.clone(),
        }),
        (None, None) => None,
        _ => return Err(Error::Protocol("incomplete international account")),
    };
    let national = match (&account.konto_depotnummer, &account.kreditinstitutskennung) {
        (Some(number), Some(bank)) => Some(NationalAccount {
            number: number.clone(),
            subaccount: account.unterkontomerkmal.clone(),
            bank: bank.clone(),
        }),
        (None, None) if account.unterkontomerkmal.is_none() => None,
        _ => return Err(Error::Protocol("incomplete national account")),
    };
    match (international, national) {
        (Some(international), Some(national)) => Ok(Account::Both {
            international,
            national,
        }),
        (Some(intl), None) => Ok(Account::International(intl)),
        (None, Some(nat)) => Ok(Account::National(nat)),
        (None, None) => Err(Error::Protocol("missing account identifiers")),
    }
}

#[cfg(test)]
mod tests {
    use super::Pages;
    use crate::dialog::request::{ResponseCode, ResponseSegments};

    #[test]
    fn rejects_incomplete_and_over_budget_final_pages() {
        let mut response = ResponseSegments::new();
        response.codes = vec![ResponseCode::new("3000".into(), "partial".into())];
        assert!(Pages::default().next(&response).is_err());
        response.codes.clear();
        response.data = crate::parse_message(b"HIVMK:4:1:3+@2@ok'").expect("pending report");
        let mut pages = Pages {
            size: 64 * 1024 * 1024,
            ..Default::default()
        };
        assert!(pages.next(&response).is_err());
    }
}
