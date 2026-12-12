//! Depot statements assembled from one or more correlated replies.

use jiff::civil::Date;

use super::{
    InstrumentReference, Pages, QuoteQuality,
    depot_docs::{
        ParseError, StatementPage, holdings::Position, parse_holdings_document,
        parse_transactions_document, transactions::Transaction,
    },
    has_no_entries, records,
};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    dialog::request::ResponseSegments,
    field::CurrencyCode,
    segments::{
        SegmentPayload,
        hi::{Hiwdu5, Hiwdus5, Hiwpd6, Hiwpds6},
        hk::{Hkwdu5, Hkwpd6},
    },
    transport::Transport,
};

#[cfg(test)]
mod tests;

/// Preferences for valuing a single depot. Omitted values use the bank's defaults.
#[derive(Clone, Debug, Default)]
pub struct HoldingsOptions {
    /// Preferred reporting currency, if selectable at the bank.
    pub currency: Option<CurrencyCode>,
    /// Preferred quote quality, if selectable at the bank.
    pub quote_quality: Option<QuoteQuality>,
}

/// Limits a movement statement to one instrument or calendar interval.
#[derive(Clone, Debug, Default)]
pub struct DepotTransactions {
    /// Includes all depots accessible to the customer, using the supplied depot as reference.
    pub all_depots: bool,
    /// Restricts the inquiry to this security.
    pub instrument: Option<InstrumentReference>,
    /// Earliest requested date, inclusive.
    pub from: Option<Date>,
    /// Latest requested date, inclusive.
    pub through: Option<Date>,
}

/// Checks that a page is either explicitly empty or has exactly one fragment.
fn fragment<R: SegmentPayload>(response: &ResponseSegments) -> Result<Option<R>, Error> {
    let mut records = records::<R>(response)?;
    if records.len() == 1 {
        return Ok(records.pop());
    }
    if records.is_empty() && has_no_entries(response) {
        return Ok(None);
    }
    Err(Error::Protocol("expected one depot report fragment"))
}

impl<T: Transport> Client<T> {
    /// Downloads a complete SRG 1998 MT 535 holdings statement or `None` for no entries.
    pub fn securities_holdings_document(
        &mut self,
        depot: &AccountId,
        options: &HoldingsOptions,
    ) -> Operation<impl Future<Output = Result<Option<Vec<u8>>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let version = caps.negotiate(depot, "HKWPD", "HIWPDS", &[6])?;
            let params = caps
                .parameter("HIWPDS", version)
                .ok_or(Error::Unsupported("HIWPDS"))?
                .decode_as::<Hiwpds6>()
                .map_err(Error::Decode)?
                .parameter_depotaufstellung;
            if (options.currency.is_some() && !params.waehrung_der_depotaufstellung_waehlbar)
                || (options.quote_quality.is_some() && !params.kursqualitaet_waehlbar)
            {
                return Err(Error::Unsupported("requested depot valuation preference"));
            }
            let account = caps
                .account(depot)?
                .account
                .clone()
                .ok_or(Error::Unsupported("depot lacks domestic identifiers"))?;
            self.collect_depot_report(
                |cursor| Hkwpd6 {
                    depot: account.clone(),
                    waehrung_der_depotaufstellung: options.currency,
                    kursqualitaet: options.quote_quality.map(QuoteQuality::wire),
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: cursor,
                },
                |r: Hiwpd6| r.depotaufstellung,
            )
            .await
        })
    }

    /// Downloads a complete SRG 1998 MT 536 movement statement or `None` for no entries.
    pub fn securities_transactions_document(
        &mut self,
        depot: &AccountId,
        query: &DepotTransactions,
    ) -> Operation<impl Future<Output = Result<Option<Vec<u8>>, Error>>> {
        self.steps.clone().run(async move {
            if query
                .from
                .zip(query.through)
                .is_some_and(|(from, through)| from > through)
            {
                return Err(Error::Protocol("inverted depot movement date range"));
            }
            if let Some(instrument) = &query.instrument {
                instrument.validate()?;
            }
            let caps = self.capabilities();
            let version = caps.negotiate(depot, "HKWDU", "HIWDUS", &[5])?;
            caps.parameter("HIWDUS", version)
                .ok_or(Error::Unsupported("HIWDUS"))?
                .decode_as::<Hiwdus5>()
                .map_err(Error::Decode)?;
            let account = caps
                .account(depot)?
                .account
                .clone()
                .ok_or(Error::Unsupported("depot lacks domestic identifiers"))?;
            self.collect_depot_report(
                |cursor| Hkwdu5 {
                    depot: account.clone(),
                    alle_depots: query.all_depots,
                    wertpapierreferenz: query.instrument.as_ref().map(InstrumentReference::wire),
                    zeitraum_von: query.from,
                    zeitraum_bis: query.through,
                    maximale_anzahl_eintraege: None,
                    aufsetzpunkt: cursor,
                },
                |r: Hiwdu5| r.umsatzauskunft,
            )
            .await
        })
    }

    /// Retrieves holdings in statement order, preserving quantities and page boundaries.
    pub fn securities_holdings(
        &mut self,
        depot: &AccountId,
        options: &HoldingsOptions,
    ) -> Operation<impl Future<Output = Result<Vec<StatementPage<Position>>, Error>>> {
        self.steps.clone().run(async move {
            let Some(document) = self.securities_holdings_document(depot, options).await? else {
                return Ok(Vec::new());
            };
            let pages = parse_holdings_document(&document)
                .map_err(|ParseError::Invalid(reason)| Error::Protocol(reason))?;
            self.check_depot_pages(depot, &pages)?;
            Ok(pages)
        })
    }

    /// Retrieves depot movements without merging transactions for the same instrument.
    pub fn securities_transactions(
        &mut self,
        depot: &AccountId,
        query: &DepotTransactions,
    ) -> Operation<impl Future<Output = Result<Vec<StatementPage<Transaction>>, Error>>> {
        self.steps.clone().run(async move {
            let Some(document) = self.securities_transactions_document(depot, query).await? else {
                return Ok(Vec::new());
            };
            let pages = parse_transactions_document(&document)
                .map_err(|ParseError::Invalid(reason)| Error::Protocol(reason))?;
            if !query.all_depots {
                self.check_depot_pages(depot, &pages)?;
            }
            Ok(pages)
        })
    }

    /// Compares the reported safekeeping account with the selected UPD account.
    fn check_depot_pages<R>(
        &self,
        depot: &AccountId,
        pages: &[StatementPage<R>],
    ) -> Result<(), Error> {
        let account = self
            .capabilities()
            .account(depot)?
            .account
            .as_ref()
            .ok_or(Error::Unsupported("depot lacks domestic identifiers"))?;
        if pages.iter().any(|page| {
            !page.account.split_once('/').is_some_and(|(bank, number)| {
                number == account.number
                    && account.bank.code.as_deref().is_none_or(|code| code == bank)
            })
        }) {
            return Err(Error::Protocol("unexpected depot in statement"));
        }
        Ok(())
    }

    /// Reassembles transparent data before any interpretation of the SWIFT records.
    async fn collect_depot_report<P: SegmentPayload, R: SegmentPayload>(
        &mut self,
        request: impl Fn(Option<String>) -> P,
        bytes: impl Fn(R) -> Vec<u8>,
    ) -> Result<Option<Vec<u8>>, Error> {
        let mut pages = Pages::default();
        let mut document = Vec::new();
        let mut cursor = None;
        loop {
            let response = self.exchange(request(cursor)).await?;
            cursor = pages.next(&response)?;
            let Some(part) = fragment::<R>(&response)? else {
                return if document.is_empty() {
                    Ok(None)
                } else {
                    Err(Error::Protocol("no entries after partial depot statement"))
                };
            };
            let part = bytes(part);
            if part.is_empty() {
                return Err(Error::Protocol("empty depot statement fragment"));
            }
            if document.len().saturating_add(part.len()) > 64 * 1024 * 1024 {
                return Err(Error::Unsupported("depot statement exceeds 64 MiB"));
            }
            document.extend(part);
            if cursor.is_none() {
                return Ok(Some(document));
            }
        }
    }
}
