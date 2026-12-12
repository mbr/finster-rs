//! Versioned quotations, holdings, and single-submission term deposit orders.

use model::{Amendment, Deposit, DepositScope, Offer, Opening, Renewal};

use super::{Pages, records};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, Capabilities},
        operation::{Guard, Operation},
    },
    dialog::request::ResponseSegments,
    field::{
        CurrencyCode, NationalAccount,
        schema::layouts::{FestgeldkonditionV3, VersionDerKonditionenV1},
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

pub mod model;

/// Referenced processing status, not a local inference from transport success.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrderStatus {
    /// Bank accepted the order for processing.
    Accepted,
    /// Bank reports execution.
    Executed,
}

/// Current and previous identifiers from the bank's order confirmation.
pub struct Confirmation {
    /// Whether the order was accepted or executed.
    pub status: OrderStatus,
    /// Current investment account, if assigned.
    pub account: Option<NationalAccount>,
    /// Current contract reference, if assigned.
    pub reference: Option<String>,
    /// Replaced investment account, if reassigned.
    pub previous_account: Option<NationalAccount>,
    /// Replaced contract reference, if reassigned.
    pub previous_reference: Option<String>,
    /// Revised terms, if reported for a renewal.
    pub terms: Option<FestgeldkonditionV3>,
}

/// A single-use choice of terms for the original opening instructions.
#[must_use = "dropping an offer selection poisons the client"]
pub struct Pending<'a, T: Transport> {
    /// Reserves the original dialog across offer selection.
    guard: Guard,
    /// Dialog that obtained the quotations.
    client: &'a mut Client<T>,
    /// Funding account resolved during preflight.
    debit: NationalAccount,
    /// Principal and settlement instructions supplied by the caller.
    instructions: Opening,
    /// Bank permissions negotiated for this opening.
    parameters: hi::Hifgns4,
    /// Versioned tiers in the order returned by the bank.
    offers: Vec<Offer>,
}

impl<T: Transport> Pending<'_, T> {
    /// Lists the current offers in the order accepted by [`Self::select`].
    pub fn offers(&self) -> &[Offer] {
        &self.offers
    }

    /// Validates the zero-based offer index and submits the opening once.
    ///
    /// On an indeterminate outcome, inspect holdings rather than resubmitting.
    pub fn select(
        self,
        index: usize,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.guard.resume(async move {
            let offer = self
                .offers
                .into_iter()
                .nth(index)
                .ok_or(Error::Protocol("no current deposit tier selected"))?;
            let request = self
                .instructions
                .request(self.debit, offer, self.parameters)
                .map_err(Error::Protocol)?;
            let response = self.client.exchange(request).await?;
            let status = status(&response)?;
            let row = one::<hi::Hifgn4>(&response)?;
            Ok(Confirmation {
                status,
                account: row.anlagekonto,
                reference: row.kontraktreferenz,
                previous_account: None,
                previous_reference: None,
                terms: None,
            })
        })
    }
}

/// Checks the identity preceding any bank-side replacement of a holding.
fn check_replacement(
    original: &(NationalAccount, Option<String>),
    current: &NationalAccount,
    previous: Option<&NationalAccount>,
    previous_reference: Option<&String>,
) -> Result<(), Error> {
    if previous.unwrap_or(current) != &original.0
        || previous_reference.is_some_and(|r| original.1.as_ref() != Some(r))
    {
        return Err(Error::Protocol(
            "deposit replacement does not match the submitted holding",
        ));
    }
    Ok(())
}

/// Requires an explicit outcome, never following continuation on a mutation.
fn status(response: &ResponseSegments) -> Result<OrderStatus, Error> {
    let has = |code| response.codes.iter().any(|c| c.message.code() == code);
    if response.has_error() || has("3040") || has("3000") {
        return Err(Error::Protocol("unexpected term deposit order feedback"));
    }
    if has("0020") {
        Ok(OrderStatus::Executed)
    } else if has("0010") {
        Ok(OrderStatus::Accepted)
    } else {
        Err(Error::Protocol(
            "missing term deposit order acknowledgement",
        ))
    }
}

/// Decodes the single confirmation segment required for an order.
fn one<R: SegmentPayload>(response: &ResponseSegments) -> Result<R, Error> {
    let mut records = records::<R>(response)?;
    if records.len() != 1 {
        return Err(Error::Protocol("expected one term deposit confirmation"));
    }
    Ok(records.remove(0))
}

/// Checks that no unrelated holding entered an account- or contract-scoped result.
fn matches_scope(
    account: &NationalAccount,
    reference: Option<&String>,
    all: bool,
    row: &hi::Hifgb4,
) -> bool {
    all || row.anlagekonto == *account
        && reference.is_none_or(|r| row.kontraktreferenz.as_ref() == Some(r))
}

/// Decodes the exact declaration selected during preflight.
fn parameters<P: SegmentPayload>(caps: &Capabilities) -> Result<P, Error> {
    caps.parameter(P::TYPE, P::VERSION)
        .ok_or(Error::Unsupported("missing deposit parameters"))?
        .decode_as()
        .map_err(Error::Decode)
}

/// Resolves the deposit account within the same snapshot that listed the holding.
fn authorize_holding(
    caps: &Capabilities,
    holding: &Deposit,
    order: &str,
    bpd: &str,
) -> Result<(), Error> {
    caps.account(&holding.1)?;
    let mut matching = caps
        .accounts()
        .filter(|(_, r)| r.account.as_ref() == Some(&holding.0.anlagekonto));
    let (id, _) = matching
        .next()
        .ok_or(Error::Unsupported("deposit account missing from UPD"))?;
    if matching.next().is_some() {
        return Err(Error::Protocol("ambiguous UPD deposit account"));
    }
    caps.negotiate(id, order, bpd, &[4])?;
    Ok(())
}

/// Accepts an empty result only when the bank reports no available information.
fn empty_page(response: &ResponseSegments) -> bool {
    response.data.is_empty() && response.codes.iter().any(|c| c.message.code() == "3010")
}

impl<T: Transport> Client<T> {
    /// Lists current offers and preserves the version of each selected tier.
    pub fn term_deposit_terms(
        &mut self,
        currency: CurrencyCode,
    ) -> Operation<impl Future<Output = Result<Vec<Offer>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.check_general("HKFGK")?;
            caps.negotiate_bank("HIFGKS", &[3])?;
            let p = parameters::<hi::Hifgks3>(caps)?;
            if !p
                .parameter_festgeldkonditionen
                .waehrung_der_konditionen
                .contains(&currency)
            {
                return Err(Error::Unsupported("term deposit currency"));
            }
            let mut pages = Pages::default();
            let mut point = None;
            let mut offers = Vec::new();
            loop {
                let response = self
                    .exchange(hk::Hkfgk3 {
                        waehrung_der_konditionen: currency,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: point,
                    })
                    .await?;
                point = pages.next(&response)?;
                if point.is_none() && empty_page(&response) {
                    break;
                }
                let row = one::<hi::Hifgk3>(&response)?;
                let version = row.version_der_konditionen;
                offers.extend(row.festgeldkondition.into_iter().map(|tier| Offer {
                    currency,
                    version: VersionDerKonditionenV1 {
                        konditionenversion: version.konditionenversion.clone(),
                        datum_der_uebermittlung: version.datum_der_uebermittlung,
                        uhrzeit_der_uebermittlung: version.uhrzeit_der_uebermittlung,
                    },
                    tier,
                }));
                if point.is_none() {
                    break;
                }
            }
            Ok(offers)
        })
    }

    /// Collects every page of the selected deposit inventory.
    pub fn term_deposits(
        &mut self,
        scope: DepositScope,
    ) -> Operation<impl Future<Output = Result<Vec<Deposit>, Error>>> {
        self.steps.clone().run(async move {
            let (id, reference, all) = match &scope {
                DepositScope::Contract(a, r) => (a, Some(r.clone()), false),
                DepositScope::Account(a) => (a, None, false),
                DepositScope::All(a) => (a, None, true),
            };
            let caps = self.capabilities();
            caps.negotiate(id, "HKFGB", "HIFGBS", &[4])?;
            let account = caps
                .account(id)?
                .account
                .clone()
                .ok_or(Error::Unsupported("national account required"))?;
            let mut pages = Pages::default();
            let mut point = None;
            let mut result = Vec::new();
            loop {
                let response = self
                    .exchange(hk::Hkfgb4 {
                        anlagekonto: account.clone(),
                        kontraktreferenz: reference.clone(),
                        alle_konten: all,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: point,
                    })
                    .await?;
                point = pages.next(&response)?;
                if response.data.is_empty() && !(point.is_none() && empty_page(&response)) {
                    return Err(Error::Protocol("missing deposit holdings"));
                }
                for row in records::<hi::Hifgb4>(&response)? {
                    if !matches_scope(&account, reference.as_ref(), all, &row) {
                        return Err(Error::Protocol("deposit holding outside requested scope"));
                    }
                    result.push(Deposit(row, *id));
                }
                if point.is_none() {
                    break;
                }
            }
            Ok(result)
        })
    }

    /// Fetches current offers without submitting an opening order.
    ///
    /// Only [`Pending::select`] submits the order. Dropping the choice poisons the client.
    pub fn open_term_deposit(
        &mut self,
        debit: &AccountId,
        instructions: Opening,
    ) -> Operation<impl Future<Output = Result<Pending<'_, T>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(debit, "HKFGN", "HIFGNS", &[4])?;
            let account = caps
                .account(debit)?
                .account
                .clone()
                .ok_or(Error::Unsupported("national debit account required"))?;
            let parameters = parameters::<hi::Hifgns4>(caps)?;
            let offers = self
                .term_deposit_terms(instructions.amount.currency)
                .await?;
            Ok(Pending {
                guard: self.steps.suspend(),
                client: self,
                debit: account,
                instructions,
                parameters,
                offers,
            })
        })
    }

    /// Amends permitted settlement instructions without altering principal or term.
    pub fn amend_term_deposit(
        &mut self,
        holding: Deposit,
        change: Amendment,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.steps.clone().run(async move {
            authorize_holding(self.capabilities(), &holding, "HKFGA", "HIFGAS")?;
            let original = (
                holding.0.anlagekonto.clone(),
                holding.0.kontraktreferenz.clone(),
            );
            let p = parameters::<hi::Hifgas4>(self.capabilities())?;
            let request = holding.amend(change, p).map_err(Error::Protocol)?;
            let response = self.exchange(request).await?;
            let status = status(&response)?;
            let row = one::<hi::Hifga4>(&response)?;
            check_replacement(
                &original,
                &row.anlagekonto,
                row.anlagekonto_alt.as_ref(),
                row.kontraktreferenz_alt.as_ref(),
            )?;
            Ok(Confirmation {
                status,
                account: Some(row.anlagekonto),
                reference: row.kontraktreferenz,
                previous_account: row.anlagekonto_alt,
                previous_reference: row.kontraktreferenz_alt,
                terms: None,
            })
        })
    }

    /// Orders renewal at the rate in effect when the next period starts.
    pub fn renew_term_deposit(
        &mut self,
        holding: Deposit,
        next: Renewal,
    ) -> Operation<impl Future<Output = Result<Confirmation, Error>>> {
        self.steps.clone().run(async move {
            authorize_holding(self.capabilities(), &holding, "HKFGP", "HIFGPS")?;
            let original = (
                holding.0.anlagekonto.clone(),
                holding.0.kontraktreferenz.clone(),
            );
            let request = holding.renew(next).map_err(Error::Protocol)?;
            let response = self.exchange(request).await?;
            let status = status(&response)?;
            let row = one::<hi::Hifgp4>(&response)?;
            check_replacement(
                &original,
                &row.anlagekonto,
                row.anlagekonto_alt.as_ref(),
                row.kontraktreferenz_alt.as_ref(),
            )?;
            Ok(Confirmation {
                status,
                account: Some(row.anlagekonto),
                reference: row.kontraktreferenz,
                previous_account: row.anlagekonto_alt,
                previous_reference: row.kontraktreferenz_alt,
                terms: row.festgeldkondition,
            })
        })
    }

    /// Revokes a pending opening using the details in the bank's inventory.
    pub fn revoke_term_deposit_opening(
        &mut self,
        holding: Deposit,
    ) -> Operation<impl Future<Output = Result<OrderStatus, Error>>> {
        self.steps.clone().run(async move {
            authorize_holding(self.capabilities(), &holding, "HKFGW", "HIFGWS")?;
            let request = holding.revoke_opening().map_err(Error::Protocol)?;
            let response = self.exchange(request).await?;
            revocation(&response)
        })
    }

    /// Revokes only the next-period instructions reported in the inventory.
    pub fn revoke_term_deposit_renewal(
        &mut self,
        holding: Deposit,
    ) -> Operation<impl Future<Output = Result<OrderStatus, Error>>> {
        self.steps.clone().run(async move {
            authorize_holding(self.capabilities(), &holding, "HKFPW", "HIFPWS")?;
            let request = holding.revoke_renewal().map_err(Error::Protocol)?;
            let response = self.exchange(request).await?;
            revocation(&response)
        })
    }
}

/// Requires a feedback-only cancellation acknowledgement.
fn revocation(response: &ResponseSegments) -> Result<OrderStatus, Error> {
    if !response.data.is_empty() {
        return Err(Error::Protocol("unexpected deposit revocation data"));
    }
    status(response)
}

#[cfg(test)]
mod opening_flow;
#[cfg(test)]
mod tests;
