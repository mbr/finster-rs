//! Initiation of C-transactions for selected credit transfers in an existing batch.

use std::collections::HashMap;

use super::{inventory::RecallDetails, transfers::document::TransferDocument};
use crate::{
    client::{Client, Error, operation::Operation},
    dialog::request::ResponseCode,
    segments::{hi::Hictas1, hk::Hkcta1},
    transport::Transport,
};

impl<T: Transport> Client<T> {
    /// Requests cancellation for selected references from a transfer inventory.
    ///
    /// An acknowledgement means the request was accepted, not that funds were
    /// recovered. An empty selection never implicitly requests the whole batch.
    /// After uncertain delivery, inspect the inventory rather than retrying.
    pub fn request_transfer_recall(
        &mut self,
        details: &RecallDetails,
        references: &[&str],
    ) -> Operation<impl Future<Output = Result<Vec<ResponseCode>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(details.account_id(), "HKCTA", "HICTAS", &[1])?;
            let p = caps
                .parameter("HICTAS", 1)
                .ok_or(Error::Unsupported("missing cancellation parameters"))?
                .decode_as::<Hictas1>()
                .map_err(Error::Decode)?
                .parameter_ausloesen_von_ctransaktionen;
            if !matches!(p.erlaubte_sepaauftragsart.as_str(), "1" | "3") {
                return Err(Error::Unsupported("transfer cancellations not permitted"));
            }
            if references.is_empty()
                || p.maximale_anzahl_referenzen
                    .is_some_and(|max| references.len() as u64 > max)
            {
                return Err(Error::Protocol("invalid transfer recall selection size"));
            }
            let mut available = HashMap::new();
            for page in details.pages() {
                TransferDocument::new(&page.sepa_descriptor, &page.sepa_pain_message)?;
                for info in &page.informationen_zur_referenz {
                    if available
                        .insert(
                            info.referenz.as_str(),
                            info.status_sepaauftrag.as_deref() != Some("5"),
                        )
                        .is_some()
                    {
                        return Err(Error::Protocol(
                            "duplicate cancellation reference in inventory",
                        ));
                    }
                }
            }
            if references
                .iter()
                .any(|r| available.remove(*r) != Some(true))
            {
                return Err(Error::Protocol(
                    "unknown, repeated or previously recalled transfer reference",
                ));
            }
            let account = self.payment_account(details.account_id()).await?;
            if account.iban.as_ref() != Some(details.iban()) {
                return Err(Error::Protocol("transfer recall account mismatch"));
            }
            let response = self
                .exchange(Hkcta1 {
                    auftragsidentifikation: details.order_id().into(),
                    kontoverbindung_international: account,
                    referenz: references.iter().map(|r| (*r).to_owned()).collect(),
                })
                .await?;
            if !response.data.is_empty()
                || response.codes.is_empty()
                || response
                    .codes
                    .iter()
                    .any(|c| !matches!(c.message.code(), "0010" | "0020"))
            {
                return Err(Error::Unconfirmed {
                    codes: response
                        .codes
                        .iter()
                        .map(|c| c.message.code().to_owned())
                        .collect(),
                });
            }
            Ok(response.codes)
        })
    }
}
