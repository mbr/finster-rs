//! Market quotes for an instrument or a bank-defined package.

use jiff::civil::{Date, Time};

use super::depot_job;
use crate::{
    client::{
        Client, Error,
        capabilities::AccountId,
        investments::{InstrumentReference, Pages, QuoteQuality, has_no_entries, records},
        operation::Operation,
    },
    dialog::request::ResponseSegments,
    field::{
        CurrencyCode, Decimal, NationalAccount,
        schema::layouts::{BoersenkursV1, ParameterWertpapierkurseV2},
    },
    segments::{
        hi::{Hiwpk3, Hiwpks3},
        hk::Hkwpk3,
    },
    transport::Transport,
};

/// Identifies the instruments for which prices are requested.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuoteSelection {
    /// A single instrument identified by its reference.
    Instrument(InstrumentReference),
    /// A named collection advertised by the bank. Its contents are independent
    /// of venue selection.
    Package(String),
}

/// Restricts quote selection and the number of records per page.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct QuoteOptions {
    /// ISO 10383 market identifier code for an individual instrument.
    /// A bank-defined package need not respect this filter.
    pub venue: Option<String>,
    /// Desired freshness, if selectable at the bank.
    pub quality: Option<QuoteQuality>,
    /// Maximum number of entries per response.
    pub page_size: Option<u16>,
}

/// Checks conditional request fields against the bank's quote parameters.
fn validate(
    parameters: &ParameterWertpapierkurseV2,
    has_depot: bool,
    selection: &QuoteSelection,
    options: &QuoteOptions,
) -> Result<(), Error> {
    if parameters.depot_erforderlich && !has_depot {
        return Err(Error::Unsupported(
            "a custody account is required for quotes",
        ));
    }
    if let QuoteSelection::Package(package) = selection
        && !parameters.kurspaket.contains(package)
    {
        return Err(Error::Unsupported("quote package is not advertised"));
    }
    if options.quality.is_some() && !parameters.kursqualitaet_waehlbar {
        return Err(Error::Unsupported("quote quality is not selectable"));
    }
    if let Some(venue) = &options.venue {
        if venue.len() != 4
            || !venue
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Err(Error::Protocol(
                "venue must be a four-character market identifier code",
            ));
        }
        if !parameters
            .zulaessige_boersenplaetze
            .as_ref()
            .is_some_and(|venues| venues.split(';').any(|v| v == venue))
        {
            return Err(Error::Unsupported("quote venue is not advertised"));
        }
    }
    if matches!(options.page_size, Some(0 | 10_000..)) {
        return Err(Error::Protocol(
            "quote page size must be between 1 and 9999",
        ));
    }
    Ok(())
}

/// Builds the request after validating the selection against the bank's BPD.
fn request(
    parameters: &ParameterWertpapierkurseV2,
    depot: Option<&NationalAccount>,
    selection: &QuoteSelection,
    options: &QuoteOptions,
) -> Result<Hkwpk3, Error> {
    validate(parameters, depot.is_some(), selection, options)?;
    let (reference, package) = match selection {
        QuoteSelection::Instrument(reference) => {
            reference.validate()?;
            (Some(reference.wire()), None)
        }
        QuoteSelection::Package(package) => (None, Some(package.clone())),
    };
    Ok(Hkwpk3 {
        depot: depot.cloned(),
        wertpapierreferenz: reference,
        boersenplatz: options.venue.clone(),
        kurspaket: package,
        kursqualitaet: options.quality.map(QuoteQuality::wire),
        maximale_anzahl_eintraege: options.page_size.map(u64::from),
        aufsetzpunkt: None,
    })
}

/// Decodes all instrument and venue records in a correlated quote page.
fn quotes_on_page(response: &ResponseSegments) -> Result<Vec<Quote>, Error> {
    if response.data.is_empty() && !has_no_entries(response) {
        return Err(Error::Protocol("missing securities quote response"));
    }
    records::<Hiwpk3>(response)?
        .into_iter()
        .map(Quote::try_from)
        .collect()
}

/// A dated market price expressed as an exact decimal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarketPrice {
    /// Quoted price.
    pub value: Decimal,
    /// Quotation currency for per-unit prices.
    pub currency: Option<CurrencyCode>,
    /// Market qualifier attached to the price.
    pub qualifier: Option<String>,
    /// Local trading date.
    pub date: Date,
    /// Local trading time, when reported.
    pub time: Option<Time>,
    /// Venue reported for this individual price.
    pub venue: Option<String>,
}

impl From<BoersenkursV1> for MarketPrice {
    fn from(price: BoersenkursV1) -> Self {
        Self {
            value: price.kurs,
            currency: price.waehrung_der_kursnotierung,
            qualifier: price.kurszusatz,
            date: price.datum,
            time: price.uhrzeit,
            venue: price.boersenplatz,
        }
    }
}

impl<T: Transport> Client<T> {
    /// Fetches quotes for an instrument or advertised package across all pages.
    pub fn quotes(
        &mut self,
        depot: Option<&AccountId>,
        selection: &QuoteSelection,
        options: &QuoteOptions,
    ) -> Operation<impl Future<Output = Result<Vec<Quote>, Error>>> {
        self.steps.clone().run(async move {
            let (version, account) = depot_job(self, depot, "HKWPK", "HIWPKS", &[3])?;
            let parameters = self
                .capabilities()
                .parameter("HIWPKS", version)
                .ok_or(Error::Unsupported("missing securities quote parameters"))?
                .decode_as::<Hiwpks3>()
                .map_err(Error::Decode)?
                .parameter_wertpapierkurse;
            let mut cursor = None;
            let mut pages = Pages::default();
            let mut result = Vec::new();
            loop {
                let mut query = request(&parameters, account.as_ref(), selection, options)?;
                query.aufsetzpunkt = cursor;
                let response = self.exchange(query).await?;
                let quotes = quotes_on_page(&response)?;
                if let QuoteSelection::Instrument(reference) = selection {
                    for quote in &quotes {
                        if &quote.instrument != reference
                            || options
                                .venue
                                .as_ref()
                                .is_some_and(|venue| venue != &quote.venue)
                        {
                            return Err(Error::Protocol(
                                "bank returned a quote for another instrument or venue",
                            ));
                        }
                    }
                }
                result.extend(quotes);
                cursor = pages.next(&response)?;
                if cursor.is_none() {
                    return Ok(result);
                }
            }
        })
    }
}

/// Basis in which the reported prices are expressed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuotationUnit {
    /// Price per unit.
    PerUnit,
    /// Percentage of nominal value.
    Percent,
    /// Per thousand of nominal value.
    PerMille,
    /// Index points.
    Points,
    /// Other quotation basis.
    Other,
}

impl TryFrom<&str> for QuotationUnit {
    type Error = Error;

    fn try_from(code: &str) -> Result<Self, Error> {
        match code {
            "1" => Ok(Self::PerUnit),
            "2" => Ok(Self::Percent),
            "3" => Ok(Self::PerMille),
            "4" => Ok(Self::Points),
            "9" => Ok(Self::Other),
            _ => Err(Error::Protocol("unknown quotation unit")),
        }
    }
}

/// Time window used for the high and low prices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RangePeriod {
    /// Rolling twelve-month window.
    TrailingYear,
    /// Since January 1 of the current year.
    YearToDate,
}

/// Prices and trading data reported for one instrument on one market.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quote {
    /// Instrument identified by the bank.
    pub instrument: InstrumentReference,
    /// Display name supplied by the bank.
    pub name: String,
    /// Market identifier code.
    pub venue: String,
    /// Quotation basis.
    pub quotation_unit: QuotationUnit,
    /// Period for the high and low.
    pub range_period: Option<RangePeriod>,
    /// Trading volume.
    pub turnover: Option<Decimal>,
    /// Cash price.
    pub spot: Option<MarketPrice>,
    /// Pre-market price.
    pub pre_market: Option<MarketPrice>,
    /// Opening price.
    pub opening: Option<MarketPrice>,
    /// Most recent price.
    pub last: Option<MarketPrice>,
    /// After-hours price.
    pub after_hours: Option<MarketPrice>,
    /// Previous day's price.
    pub previous_day: Option<MarketPrice>,
    /// High for the reported period.
    pub year_high: Option<MarketPrice>,
    /// Low for the reported period.
    pub year_low: Option<MarketPrice>,
    /// Issue price for a fund.
    pub issue: Option<MarketPrice>,
    /// Redemption price for a fund.
    pub redemption: Option<MarketPrice>,
}

impl TryFrom<Hiwpk3> for Quote {
    type Error = Error;

    fn try_from(q: Hiwpk3) -> Result<Self, Error> {
        let quotation_unit = q.einheit_der_effektennotiz.as_str().try_into()?;
        let price = |value: Option<BoersenkursV1>| -> Result<Option<MarketPrice>, Error> {
            if quotation_unit != QuotationUnit::PerUnit
                && value
                    .as_ref()
                    .is_some_and(|p| p.waehrung_der_kursnotierung.is_some())
            {
                return Err(Error::Protocol(
                    "only per-unit prices may carry a quotation currency",
                ));
            }
            Ok(value.map(Into::into))
        };
        Ok(Self {
            instrument: q.wertpapierreferenz.try_into()?,
            name: q.wertpapierbezeichnung,
            venue: q.boersenplatz,
            quotation_unit,
            range_period: match q.zeitbezug.as_deref() {
                None => None,
                Some("1") => Some(RangePeriod::TrailingYear),
                Some("2") => Some(RangePeriod::YearToDate),
                _ => return Err(Error::Protocol("unknown high/low period")),
            },
            turnover: q.wertpapierumsatz,
            spot: price(q.kassakurs)?,
            pre_market: price(q.vorboerse)?,
            opening: price(q.eroeffnungskurs)?,
            last: price(q.letzter_kurs)?,
            after_hours: price(q.nachboerse)?,
            previous_day: price(q.vortageskurs)?,
            year_high: price(q.jahreshoechststand)?,
            year_low: price(q.jahrestiefststand)?,
            issue: price(q.ausgabepreis)?,
            redemption: price(q.ruecknahmepreis)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        InstrumentReference, QuotationUnit, QuoteOptions, QuoteQuality, QuoteSelection,
        RangePeriod, quotes_on_page, request, validate,
    };
    use crate::{dialog::request::ResponseSegments, segments::hi::Hiwpks3, wire::parse_message};

    #[test]
    fn advertised_quote_constraints_precede_request_encoding() {
        let bpd = parse_message(b"HIWPKS:3:3:2+1+1+1+J:N:XETR;XFRA:DAX'").expect("BPD fixture")[0]
            .decode_as::<Hiwpks3>()
            .expect("quote parameters")
            .parameter_wertpapierkurse;
        let package = QuoteSelection::Package("DAX".into());
        let mut options = QuoteOptions {
            venue: Some("XETR".into()),
            ..Default::default()
        };
        assert!(validate(&bpd, false, &package, &options).is_err());
        assert!(validate(&bpd, true, &package, &options).is_ok());
        assert!(
            validate(
                &bpd,
                true,
                &QuoteSelection::Package("Unknown".into()),
                &options
            )
            .is_err()
        );
        options.venue = Some("XLON".into());
        assert!(validate(&bpd, true, &package, &options).is_err());
        options.venue = None;
        options.quality = Some(QuoteQuality::RealTime);
        assert!(validate(&bpd, true, &package, &options).is_err());
        let mut bpd = bpd;
        bpd.depot_erforderlich = false;
        bpd.kursqualitaet_waehlbar = true;
        options.page_size = Some(0);
        assert!(request(&bpd, None, &package, &options).is_err());
        options.page_size = Some(50);
        let q = request(&bpd, None, &package, &options).expect("allowed package");
        assert_eq!(q.kurspaket.as_deref(), Some("DAX"));
        assert!(q.wertpapierreferenz.is_none());
        assert_eq!(q.kursqualitaet.as_deref(), Some("2"));
        assert_eq!(q.maximale_anzahl_eintraege, Some(50));
        let instrument = QuoteSelection::Instrument(InstrumentReference::Wkn("123456".into()));
        let q = request(&bpd, None, &instrument, &options).expect("instrument query");
        assert_eq!(
            q.wertpapierreferenz.expect("reference").wertpapiercode,
            "123456"
        );
        assert!(q.kurspaket.is_none());
    }

    #[test]
    fn dated_prices_remain_attached_to_their_instrument_and_market() {
        let data = parse_message(b"HIWPK:4:3:3+2:123456+Example+XETR+1+2+100,++++12,34:EUR::20241121:155900'HIWPK:5:3:3+2:123456+Example+XFRA+1'").expect("response fixture");
        let quotes = quotes_on_page(&ResponseSegments {
            data,
            codes: Vec::new(),
        })
        .expect("decoded quotes");
        let [first, second] = quotes.as_slice() else {
            panic!("two venues expected")
        };
        assert_eq!(first.instrument, InstrumentReference::Wkn("123456".into()));
        assert_eq!(first.venue, "XETR");
        assert_eq!(first.quotation_unit, QuotationUnit::PerUnit);
        assert_eq!(first.range_period, Some(RangePeriod::YearToDate));
        let last = first.last.as_ref().expect("last trade");
        assert_eq!(last.value, "12,34".parse().expect("price"));
        assert_eq!(last.currency.expect("currency").as_str(), "EUR");
        assert_eq!(last.date.to_string(), "2024-11-21");
        assert_eq!(last.time.expect("time").to_string(), "15:59:00");
        assert_eq!(second.venue, "XFRA");
        assert!(second.last.is_none());
        let inconsistent =
            parse_message(b"HIWPK:4:3:3+2:123456+Example+XETR+2+++12,34:EUR::20241121'")
                .expect("percent quote with currency");
        assert!(
            quotes_on_page(&ResponseSegments {
                data: inconsistent,
                codes: Vec::new()
            })
            .is_err()
        );
    }
}
