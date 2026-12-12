//! Inquires about indicative rates and orders foreign cash for branch pickup.

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use super::{feedback_only, next_page, records};
use crate::{
    client::{Client, Error, capabilities::AccountId, operation::Operation},
    field::{Amount, CurrencyCode, Decimal, NationalAccount, schema::layouts::BestellungV2},
    segments::{SegmentPayload, hi, hk},
    transport::Transport,
};

impl<T: Transport> Client<T> {
    /// Reads the exact supported declaration after checking its UPD scope.
    fn cash_parameters<P: SegmentPayload>(
        &self,
        account: Option<&AccountId>,
        job: &str,
    ) -> Result<P, Error> {
        self.ensure_active()?;
        let caps = self.capabilities();
        let version = match account {
            Some(id) => caps.negotiate(id, job, P::TYPE, &[P::VERSION])?,
            None => caps.negotiate_general(job, P::TYPE, &[P::VERSION])?,
        };
        caps.parameter(P::TYPE, version)
            .ok_or(Error::Unsupported(P::TYPE))?
            .decode_as()
            .map_err(Error::Decode)
    }

    /// Retrieves indicative, non-guaranteed exchange rates, not a trade quote.
    /// Only explicitly advertised euro settlement is supported.
    pub fn exchange_rates(
        &mut self,
        settlement: CurrencyCode,
        foreign: Option<CurrencyCode>,
    ) -> Operation<impl Future<Output = Result<Vec<hi::Hidvk2>, Error>>> {
        self.steps.clone().run(async move {
            let params = self
                .cash_parameters::<hi::Hidvks2>(None, "HKDVK")?
                .parameter_devisenkurse;
            if !params.abrechnungswaehrung_euro_erlaubt || settlement.as_str() != "EUR" {
                return Err(Error::Unsupported("HKDVK settlement currency"));
            }
            self.currency_pages(
                |cursor| rate_request(settlement, foreign, cursor),
                |row: &hi::Hidvk2| {
                    foreign
                        .is_none_or(|f| f == row.fremdwaehrung)
                        .then_some(row.fremdwaehrung)
                },
            )
            .await
        })
    }

    /// Retrieves non-guaranteed rates, denomination options and ordering terms.
    /// Only explicitly advertised euro settlement is supported.
    pub fn cash_order_terms(
        &mut self,
        product: CashProduct,
        settlement: CurrencyCode,
        foreign: Option<CurrencyCode>,
    ) -> Operation<impl Future<Output = Result<Vec<hi::Hisrk2>, Error>>> {
        self.steps.clone().run(async move {
            let params = self
                .cash_parameters::<hi::Hisrks2>(None, "HKSRK")?
                .parameter_sortenund_reisescheckkonditionen;
            if !params.abrechnungswaehrung_euro_erlaubt
                || settlement.as_str() != "EUR"
                || !params
                    .produktart_sorten_reiseschecks
                    .iter()
                    .any(|kind| kind == product.code())
            {
                return Err(Error::Unsupported("HKSRK currency or product"));
            }
            self.currency_pages(
                |cursor| terms_request(product, settlement, foreign, cursor),
                |row: &hi::Hisrk2| {
                    (product.code() == row.produktart_sorten_reiseschecks
                        && foreign.is_none_or(|f| f == row.fremdwaehrung))
                    .then_some(row.fremdwaehrung)
                },
            )
            .await
        })
    }

    /// Orders one mixed-denomination amount for collection at the home branch.
    ///
    /// Supply the bank's sale condition version selected from [`Self::cash_order_terms`].
    /// The version and lot size are rechecked before submitting once. Acceptance
    /// does not guarantee fulfillment. Do not retry an uncertain order.
    pub fn order_cash_or_travellers_cheques(
        &mut self,
        account: &AccountId,
        product: CashProduct,
        amount: Amount,
        condition_version: &str,
    ) -> Operation<impl Future<Output = Result<(), Error>>> {
        self.steps.clone().run(async move {
            let p = self
                .cash_parameters::<hi::Hisrbs2>(Some(account), "HKSRB")?
                .parameter_sortenund_reisescheckbestellung;
            if !p.bestellkonditionen_benoetigt
                && !p
                    .erlaubte_bestellung
                    .iter()
                    .any(|entry| entry.split_once(';') == Some((product.code(), "1")))
            {
                return Err(Error::Unsupported("HKSRB branch pickup"));
            }
            let row = self.capabilities().account(account)?;
            if row.limit.is_some()
                || row
                    .permissions
                    .iter()
                    .any(|p| p.transaction == "HKSRB" && p.limit.is_some())
            {
                return Err(Error::Unsupported("HKSRB currency-converted order limit"));
            }
            let national = row
                .account
                .clone()
                .ok_or(Error::Unsupported("HKSRB domestic account"))?;
            let settlement = row
                .currency
                .ok_or(Error::Unsupported("HKSRB settlement currency"))?;
            let terms = self
                .cash_order_terms(product, settlement, Some(amount.currency))
                .await?;
            let [term] = terms.as_slice() else {
                return Err(Error::Unsupported("HKSRB missing terms"));
            };
            let request = pickup_order(national, product, amount, condition_version, term).ok_or(
                Error::Unsupported("HKSRB amount or sale condition not offered"),
            )?;
            let response = self.exchange(request).await?;
            feedback_only(&response)
        })
    }

    /// Collects each requested currency exactly once across all reply pages.
    async fn currency_pages<P, R>(
        &mut self,
        make: impl Fn(Option<String>) -> P,
        check: impl Fn(&R) -> Option<CurrencyCode>,
    ) -> Result<Vec<R>, Error>
    where
        P: SegmentPayload,
        R: SegmentPayload,
    {
        let mut results = Vec::new();
        let mut currencies = HashSet::new();
        let mut seen = HashSet::new();
        let mut cursor = None;
        loop {
            let response = self.exchange(make(cursor)).await?;
            let page = records::<R>(&response)?;
            cursor = next_page(&response, &mut seen)?;
            if response
                .codes
                .iter()
                .any(|entry| entry.message.code() == "3010")
            {
                if results.is_empty() {
                    return Ok(results);
                }
                return Err(Error::Protocol("contradictory no-offers response"));
            }
            if page.is_empty() && cursor.is_none() {
                return Err(Error::Protocol("missing or contradictory currency offers"));
            }
            for row in page {
                let currency =
                    check(&row).ok_or(Error::Protocol("currency offer does not match inquiry"))?;
                if !currencies.insert(currency) {
                    return Err(Error::Protocol("duplicate currency offer"));
                }
                results.push(row);
            }
            if cursor.is_none() {
                return Ok(results);
            }
        }
    }
}

/// Identifies the physical product quoted or ordered by the bank.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CashProduct {
    /// Foreign notes and coins.
    Cash,
    /// Traveller's cheques for one signature.
    TravellersCheques,
    /// Traveller's cheques for two signatures.
    JointTravellersCheques,
}

impl CashProduct {
    /// Returns the FinTS product identifier.
    fn code(self) -> &'static str {
        match self {
            Self::Cash => "1",
            Self::TravellersCheques => "2",
            Self::JointTravellersCheques => "3",
        }
    }
}

/// Tests amounts at the same precision, without floating point conversion.
fn fits_lot(amount: Amount, minimum: Option<Amount>, step: Option<Amount>) -> bool {
    if amount.value.coefficient() == 0
        || [minimum, step]
            .into_iter()
            .flatten()
            .any(|bound| bound.currency != amount.currency)
    {
        return false;
    }
    let scaled = |value: Decimal| {
        u128::from(value.coefficient()) * 10u128.pow(u32::from(13 - value.scale()))
    };
    let Some(excess) =
        scaled(amount.value).checked_sub(minimum.map_or(0, |bound| scaled(bound.value)))
    else {
        return false;
    };
    step.is_none_or(|step| {
        step.value.coefficient() > 0 && excess.is_multiple_of(scaled(step.value))
    })
}

/// Builds a single mixed-denomination order under a bank's quoted sale terms.
fn pickup_order(
    account: NationalAccount,
    product: CashProduct,
    amount: Amount,
    version: &str,
    terms: &hi::Hisrk2,
) -> Option<hk::Hksrb2> {
    if terms.produktart_sorten_reiseschecks != product.code()
        || terms.fremdwaehrung != amount.currency
        || !matches!(terms.erlaubte_stueckelungsart.as_deref(), Some("1" | "3"))
        || !terms
            .stueckelungsmoeglichkeiten
            .as_ref()?
            .stueckelungsmoeglichkeit
            .iter()
            .any(|kind| kind == "3")
        || !fits_lot(amount, terms.kleinster_betrag, terms.kleinster_schritt)
    {
        return None;
    }
    let mut matching = terms
        .bestellkonditionen
        .iter()
        .filter(|term| term.konditionenversion == version);
    let selected = matching.next()?;
    if matching.next().is_some()
        || !matches!(selected.konditionenart.as_str(), "2" | "3")
        || selected.auslieferungsart != "1"
    {
        return None;
    }
    Some(hk::Hksrb2 {
        kontoverbindung_auftraggeber: account,
        produktart_sorten_reiseschecks: product.code().into(),
        konditionenversion: Some(version.into()),
        auslieferungsart: None,
        abweichende_lieferadresse: None,
        abweichende_geschaeftsstelle: None,
        gewuenschtes_ausfuehrungsdatum: None,
        bestellung: vec![BestellungV2 {
            gesamtbestellbetrag: amount,
            stueckelungsmoeglichkeit: Some("3".into()),
            stuecknennwert: None,
        }],
    })
}

/// Constructs an inquiry for indicative rates, preserving the bank's cursor.
fn rate_request(
    settlement: CurrencyCode,
    foreign: Option<CurrencyCode>,
    cursor: Option<String>,
) -> hk::Hkdvk2 {
    hk::Hkdvk2 {
        fremdwaehrung: foreign,
        abrechnungswaehrung: settlement,
        maximale_anzahl_eintraege: None,
        aufsetzpunkt: cursor,
    }
}

/// Constructs a request for the bank's conditions for one product.
fn terms_request(
    product: CashProduct,
    settlement: CurrencyCode,
    foreign: Option<CurrencyCode>,
    cursor: Option<String>,
) -> hk::Hksrk2 {
    hk::Hksrk2 {
        produktart_sorten_reiseschecks: product.code().into(),
        fremdwaehrung: foreign,
        abrechnungswaehrung: settlement,
        maximale_anzahl_eintraege: None,
        aufsetzpunkt: cursor,
    }
}
