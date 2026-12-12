//! Submits merchant-acquired card payments for SEPA clearing (C.10.5).

use jiff::civil::Date;

use super::{
    document::{Instrument, Pain008},
    require_acceptance,
};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::ResponseCode,
    field::schema::layouts::{
        KontoverbindungInternationalV1, ParameterSepaCardClearingNachrichtEinreichenV1,
    },
    segments::{hi::Hisccs1, hk::Hkscc1},
    transport::Transport,
};

#[cfg(test)]
mod tests;

/// The SCC pain profile supported by this merchant submission workflow.
const SCC: &str = "urn:iso:std:iso:20022:tech:xsd:pain.008.002.04";

/// Binds the merchant account, current clearing date and bank's SCC profile.
fn order(
    account: KontoverbindungInternationalV1,
    doc: &Pain008,
    today: Date,
    params: ParameterSepaCardClearingNachrichtEinreichenV1,
) -> Result<Hkscc1, Error> {
    let meta = doc.metadata();
    if meta.instrument != Instrument::Card
        || meta.descriptor != SCC
        || !doc.is_supported_by(&params.unterstuetzte_sepadatenformate)
    {
        return Err(Error::Unsupported(
            "card clearing profile not advertised by HISCCS",
        ));
    }
    if meta.collection_date != today
        || account.iban.as_ref() != Some(&meta.creditor.iban)
        || account.bic.as_ref() != Some(&meta.creditor.bic)
    {
        return Err(Error::Protocol(
            "card clearing date or merchant account mismatch",
        ));
    }
    if params.summenfeld_benoetigt && !meta.control_sum {
        return Err(Error::Protocol("required card clearing control sum absent"));
    }
    Ok(Hkscc1 {
        kontoverbindung_international: account,
        summenfeld: params.summenfeld_benoetigt.then_some(meta.total),
        sepa_descriptor: meta.descriptor.clone(),
        sepa_pain_message: doc.xml().to_vec(),
    })
}

impl<T: Transport> Client<T> {
    /// Submits an externally validated merchant SCC document exactly once.
    ///
    /// Requires the current German calendar date and the SCC format advertised
    /// for the merchant account. Returns the referenced receipt, including bank
    /// corrections. Acceptance does not establish settlement. After an ambiguous
    /// failure reconcile with the bank before submitting another order.
    pub fn submit_card_clearing(
        &mut self,
        merchant: &AccountId,
        document: &Pain008,
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            self.capabilities()
                .negotiate(merchant, "HKSCC", "HISCCS", &[1])?;
            let params = self
                .debit_parameter::<Hisccs1>()?
                .parameter_sepa_card_clearing_nachricht_einreichen;
            let account = self.debit_account(merchant, &document.metadata().creditor.bic)?;
            let today = crate::client::banking_now()?.date();
            let response = self
                .exchange(order(account, document, today, params)?)
                .await?;
            require_acceptance(&response)?;
            if !response.data.is_empty() {
                return Err(Error::Protocol(
                    "unexpected clearing response data; do not resubmit",
                ));
            }
            Ok(response.codes)
        })
    }
}
