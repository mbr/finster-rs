//! SEPA standing order inventories and modifications.

pub mod mutations;
mod pages;
pub mod schedule;
pub mod terms;

use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        operation::Operation,
        payments::{Pages, transfers::document::supported_descriptor},
    },
    field::schema::layouts::{
        AussetzungV3, DauerauftragdetailsV3, KontoverbindungInternationalV1,
        UnterstuetzteSepaPainMessagesV1,
    },
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

/// One standing transfer as it would run at the reported execution date.
pub struct StandingOrder {
    /// Bank-issued identification, if available.
    pub id: Option<String>,
    /// Recurrence supplied by the bank, including virtual calendar dates.
    pub schedule: DauerauftragdetailsV3,
    /// Suspension or temporary amount change, when reported.
    pub suspension: Option<AussetzungV3>,
    /// Whether this individual order can be changed.
    pub amendable: Option<bool>,
    /// Whether this individual order can be suspended.
    pub suspendable: Option<bool>,
    /// Whether this individual order can be cancelled.
    pub cancellable: Option<bool>,
    /// Descriptor of the original single-transfer document.
    pub descriptor: String,
    /// Unmodified payment document from the bank.
    pub payment: Vec<u8>,
    /// Original ordering account, retained for exact echo in changes.
    pub debtor: KontoverbindungInternationalV1,
}

impl From<hi::Hicdb1> for StandingOrder {
    fn from(r: hi::Hicdb1) -> Self {
        Self {
            id: r.auftragsidentifikation,
            debtor: r.kontoverbindung_international,
            schedule: r.dauerauftragdetails,
            suspension: r.aussetzung,
            descriptor: r.sepa_descriptor,
            payment: r.sepa_pain_message,
            amendable: r.auftrag_aenderbar,
            suspendable: r.auftrag_aussetzbar,
            cancellable: r.auftrag_loeschbar,
        }
    }
}

/// Copies the resolved international identifiers to another page request.
fn debtor(account: &KontoverbindungInternationalV1) -> KontoverbindungInternationalV1 {
    KontoverbindungInternationalV1 {
        iban: account.iban.clone(),
        bic: account.bic.clone(),
        konto_depotnummer: None,
        unterkontomerkmal: None,
        kreditinstitutskennung: None,
    }
}

impl<T: Transport> Client<T> {
    /// Resolves permission and reads the exact BPD table used for a job.
    fn standing_parameters<P: SegmentPayload>(
        &self,
        account: &AccountId,
        job: &'static str,
    ) -> Result<P, Error> {
        let caps = self.capabilities();
        caps.negotiate(account, job, P::TYPE, &[P::VERSION])?;
        caps.parameter(P::TYPE, P::VERSION)
            .ok_or(Error::Unsupported(job))?
            .decode_as()
            .map_err(Error::Decode)
    }

    /// Lists the SEPA standing orders for one account, following the bank's cursors.
    pub fn standing_orders(
        &mut self,
        account: &AccountId,
    ) -> Operation<impl Future<Output = Result<Vec<StandingOrder>, Error>>> {
        self.steps
            .clone()
            .run(async move { self.standing_inventory(account, None, false).await })
    }

    /// Returns the next execution state followed by any pending modifications in bank order.
    pub fn pending_standing_order_changes(
        &mut self,
        account: &AccountId,
        id: &str,
    ) -> Operation<impl Future<Output = Result<Vec<StandingOrder>, Error>>> {
        self.steps
            .clone()
            .run(async move { self.standing_inventory(account, Some(id), true).await })
    }

    /// Reads the full selected order before modifying it, never guessing an identifier.
    async fn current_standing_order(
        &mut self,
        account: &AccountId,
        id: &str,
    ) -> Result<StandingOrder, Error> {
        let [order]: [StandingOrder; 1] = self
            .standing_inventory(account, Some(id), false)
            .await?
            .try_into()
            .map_err(|_| Error::Protocol("expected one standing order"))?;
        Ok(order)
    }

    /// Queries one inventory kind without changing format negotiation between pages.
    async fn standing_inventory(
        &mut self,
        account: &AccountId,
        id: Option<&str>,
        pending: bool,
    ) -> Result<Vec<StandingOrder>, Error> {
        if id.is_some_and(|s| s.is_empty() || s.chars().count() > 99) {
            return Err(Error::Protocol("invalid standing order ID"));
        }
        if pending {
            self.standing_parameters::<hi::Hicdas1>(account, "HKCDA")?;
        } else {
            self.standing_parameters::<hi::Hicdbs1>(account, "HKCDB")?;
        }
        let ordering = self.payment_account(account).await?;
        let iban = ordering
            .iban
            .as_ref()
            .ok_or(Error::Protocol("missing standing order IBAN"))?;
        let formats: Vec<_> = self
            .pain_formats()?
            .into_iter()
            .filter(|s| supported_descriptor(s))
            .collect();
        if formats.is_empty() {
            return Err(Error::Unsupported("no supported standing transfer format"));
        }
        let mut pages = Pages::default();
        let mut token = None;
        let mut orders = Vec::new();
        loop {
            let formats_group = UnterstuetzteSepaPainMessagesV1 {
                sepa_descriptor: formats.clone(),
            };
            let page = if pending {
                self.exchange(hk::Hkcda1 {
                    kontoverbindung_international: Some(debtor(&ordering)),
                    unterstuetzte_sepa_pain_messages: formats_group,
                    auftragsidentifikation: id
                        .ok_or(Error::Protocol("standing order ID missing"))?
                        .to_owned(),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: token,
                })
                .await?
            } else {
                self.exchange(hk::Hkcdb1 {
                    kontoverbindung_international: debtor(&ordering),
                    unterstuetzte_sepa_pain_messages: formats_group,
                    auftragsidentifikation: id.map(str::to_owned),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: token,
                })
                .await?
            };
            token = pages.next(&page)?;
            pages::check(&page, token.is_some())?;
            for seg in page.data {
                let order = if pending {
                    let r = seg.decode_as::<hi::Hicda1>().map_err(Error::Decode)?;
                    StandingOrder {
                        id: r.auftragsidentifikation,
                        debtor: r.kontoverbindung_international,
                        schedule: r.dauerauftragdetails,
                        suspension: r.aussetzung,
                        descriptor: r.sepa_descriptor,
                        payment: r.sepa_pain_message,
                        amendable: None,
                        suspendable: None,
                        cancellable: None,
                    }
                } else {
                    seg.decode_as::<hi::Hicdb1>().map_err(Error::Decode)?.into()
                };
                if order.debtor.iban.as_ref() != Some(iban)
                    || order.debtor.bic != ordering.bic
                    || (id.is_some()
                        && (!pending || order.id.is_some())
                        && order.id.as_deref() != id)
                    || !formats.contains(&order.descriptor)
                {
                    return Err(Error::Protocol("standing order does not match request"));
                }
                order.payment_terms()?;
                orders.push(order);
            }
            if token.is_none() {
                return Ok(orders);
            }
        }
    }
}
