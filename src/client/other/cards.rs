//! Card inquiries, card blocking and paper form orders.

#[cfg(test)]
mod tests;

use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::ResponseSegments,
    field::{
        NationalAccount,
        schema::layouts::{AdresseV2, FormularV1},
    },
    segments::{
        SegmentPayload,
        hi::{Hiazk2, Hiazks2, Hikass2, Hivdbs3},
        hk::{Hkazk2, Hkkas2, Hkvdb3},
    },
    transport::Transport,
};

/// A bank-issued card bound to the account used to retrieve it.
pub struct Card {
    /// Account supplied to the card inquiry.
    account: AccountId,
    /// Bank-supplied identity and optional card attributes.
    details: Hiazk2,
}

impl Card {
    /// Returns the bank's card record, including its limit when supplied.
    pub fn details(&self) -> &Hiazk2 {
        &self.details
    }
}

/// Constructs a block request only for a bank-advertised card product.
fn block_request(account: NationalAccount, card: &Hiazk2, parameters: &Hikass2) -> Option<Hkkas2> {
    let product = format!("{};{}", card.kartenart, card.kartenbezeichnung);
    parameters
        .parameter_kartensperre
        .zulaessige_karte
        .contains(&product)
        .then(|| Hkkas2 {
            kontoverbindung_auftraggeber: account,
            kartenart: card.kartenart,
            kartennummer: card.kartennummer.clone(),
            kartenfolgenummer: card.kartenfolgenummer.clone(),
            name_karteninhaber: card.name_karteninhaber.clone(),
            gueltig_bis: card.gueltig_bis,
        })
}

/// Bank-reported state of the request to block a card.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CardBlockStatus {
    /// Request received; blocking has not been confirmed.
    Accepted,
    /// Bank reports successful execution.
    Executed,
}

/// Validates the complete, non-pageable inquiry response.
fn card_list(reply: &ResponseSegments) -> Result<Vec<Hiazk2>, Error> {
    let mut no_cards = false;
    for feedback in &reply.codes {
        match feedback.message.code() {
            "0010" | "0020" | "0900" | "0901" | "0090" => (),
            "3010" => no_cards = true,
            _ => return Err(Error::Protocol("unexpected card inquiry feedback")),
        }
    }
    let cards = super::records::<Hiazk2>(reply)?;
    if cards.is_empty() != no_cards {
        return Err(Error::Protocol("inconsistent card inquiry result"));
    }
    Ok(cards)
}

impl<T: Transport> Client<T> {
    /// Checks the account grant, national identifiers and typed BPD before use.
    fn card_job<P: SegmentPayload>(
        &self,
        id: &AccountId,
        job: &'static str,
    ) -> Result<(NationalAccount, P), Error> {
        let caps = self.capabilities();
        caps.negotiate(id, job, P::TYPE, &[P::VERSION])?;
        let account = caps
            .account(id)?
            .account
            .clone()
            .ok_or(Error::Unsupported("missing domestic account identifiers"))?;
        let params = caps
            .parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported(job))?
            .decode_as()
            .map_err(Error::Decode)?;
        Ok((account, params))
    }

    /// Lists the cards issued to this user on the selected account.
    pub fn card_details(
        &mut self,
        account: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<Card>, Error>>> {
        self.steps.clone().run(async move {
            let (national, _) = self.card_job::<Hiazks2>(account, "HKAZK")?;
            let reply = self
                .exchange(Hkazk2 {
                    kontoverbindung_auftraggeber: national,
                })
                .await?;
            Ok(card_list(&reply)?
                .into_iter()
                .map(|details| Card {
                    account: *account,
                    details,
                })
                .collect())
        })
    }

    /// Requests a total block of the selected card, not just one application.
    ///
    /// On an uncertain outcome, contact the bank rather than resubmitting.
    pub fn block_card(
        &mut self,
        card: &Card,
    ) -> Operation<impl Future<Output = Result<CardBlockStatus, Error>>> {
        self.steps.clone().run(async move {
            let (national, params) = self.card_job::<Hikass2>(&card.account, "HKKAS")?;
            let request = block_request(national, &card.details, &params).ok_or(
                Error::Unsupported("card product not advertised for blocking"),
            )?;
            let reply = self.exchange(request).await?;
            super::feedback_only(&reply)?;
            Ok(
                if reply
                    .codes
                    .iter()
                    .any(|entry| entry.message.code() == "0020")
                {
                    CardBlockStatus::Executed
                } else {
                    CardBlockStatus::Accepted
                },
            )
        })
    }

    /// Lists orderable form codes, labels and imprint options from this dialog.
    pub fn form_catalog(&self, account: &AccountId) -> Result<Vec<FormularV1>, Error> {
        let (_, params) = self.card_job::<Hivdbs3>(account, "HKVDB")?;
        Ok(params.parameter_vordruckbestellung.formular)
    }

    /// Orders paper forms. Success acknowledges the order, not delivery.
    ///
    /// On an uncertain outcome, do not resubmit without checking with the bank.
    pub fn order_forms(
        &mut self,
        account: &AccountId,
        order: FormOrder,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            let (national, params) = self.card_job::<Hivdbs3>(account, "HKVDB")?;
            let request = order.request(national, &params).ok_or(Error::Unsupported(
                "form code, quantity or imprint not permitted",
            ))?;
            let reply = self.exchange(request).await?;
            super::feedback_only(&reply)
        })
    }
}

/// Delivery instructions for ordered forms.
pub enum FormDelivery {
    /// Hold for pickup at the branch.
    Branch,
    /// Send to the address on file.
    Mail,
    /// Send to the supplied postal address.
    MailTo(Box<AdresseV2>),
}

/// An order for one kind of form from the bank's catalog.
pub struct FormOrder {
    /// Bank-defined code in the current form catalog.
    pub code: u64,
    /// Number of forms; omit for the bank's default quantity.
    pub quantity: Option<u16>,
    /// Whether to print the account holder's address on the forms.
    pub imprint: Option<bool>,
    /// Branch pickup or postal delivery instructions.
    pub delivery: FormDelivery,
}

impl FormOrder {
    /// Checks the selected form and imprint against the advertised catalog.
    fn request(self, account: NationalAccount, parameters: &Hivdbs3) -> Option<Hkvdb3> {
        let mut matches = parameters
            .parameter_vordruckbestellung
            .formular
            .iter()
            .filter(|form| form.formularcode == self.code);
        let form = matches.next()?;
        if matches.next().is_some()
            || self.quantity.is_some_and(|q| !(1..=999).contains(&q))
            || (self.imprint == Some(true) && !form.adressaufdruck_moeglich)
        {
            return None;
        }
        let (delivery, address) = match self.delivery {
            FormDelivery::Branch => ("1", None),
            FormDelivery::Mail => ("2", None),
            FormDelivery::MailTo(address) => ("2", Some(*address)),
        };
        Some(Hkvdb3 {
            kontoverbindung_auftraggeber: account,
            auslieferung: delivery.into(),
            formularcode: self.code,
            gewuenschte_anzahl: self.quantity.map(u64::from),
            adressaufdruck: self.imprint,
            adresse: address,
        })
    }
}
