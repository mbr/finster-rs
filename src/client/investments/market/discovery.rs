//! Discovers fixed-price securities offers and new issues.

use std::collections::BTreeSet;

use jiff::civil::{Date, Time};

use super::{collect_pages, depot_job, details::TradingVenue, quotes::QuotationUnit};
use crate::{
    client::{
        Client, Error, capabilities::AccountId, investments::InstrumentReference,
        operation::Operation,
    },
    field::{
        Amount, CurrencyCode, Decimal, NationalAccount,
        job::JobParameters,
        schema::layouts::{FilterNeuemissionenV1, ZeitstempelV1},
    },
    segments::{
        SegmentPayload,
        hi::{Hinea2, Hineas2, Hiwfp3, Hiwfps3},
        hk::{Hknea2, Hkwfp3},
    },
    transport::Transport,
    wire::ParsedSegment,
};

/// Restricts a search to one of the bank's advertised instrument groups.
#[derive(Clone, Debug, Default)]
pub struct FixedPriceQuery {
    /// Bank-defined group name; omit to request offers across groups.
    pub group: Option<String>,
    /// Maximum offers per page, not a limit on the combined result.
    pub page_size: Option<u16>,
}

/// Describes the stage reached by a new issue.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum IssueStatus {
    /// Securities have been allocated.
    Allocated = 1,
    /// The subscription period is open.
    Open = 2,
    /// The subscription period has closed without allocation yet.
    Closed = 3,
    /// The issue is planned for the future.
    Planned = 4,
}

/// Selects new issues by stage.
#[derive(Clone, Debug, Default)]
pub struct NewIssueQuery {
    /// Stages to include; leave empty for the bank's default selection.
    pub statuses: BTreeSet<IssueStatus>,
    /// Maximum issues per page, not a limit on the combined result.
    pub page_size: Option<u16>,
}

/// Describes one offer that can be referenced by a fixed-price order.
#[derive(Debug)]
pub struct FixedPriceOffer {
    /// Bank's reference for the offer, distinct from the instrument identifier.
    pub offer_id: String,
    /// Instrument being offered.
    pub instrument: InstrumentReference,
    /// Display name supplied by the bank.
    pub name: Option<String>,
    /// Bank-defined instrument group.
    pub group: Option<String>,
    /// Nominal rate of interest.
    pub interest_rate: Option<Decimal>,
    /// Nominal value of the instrument.
    pub face_value: Option<Amount>,
    /// Interest payment day as supplied by the bank.
    pub interest_payment_day: Option<String>,
    /// Smallest permitted purchase amount.
    pub minimum_purchase: Option<Amount>,
    /// Unit of the offered price.
    pub quotation_unit: Option<QuotationUnit>,
    /// Quoted price in the indicated unit.
    pub price: Option<Decimal>,
    /// End of the instrument's term.
    pub maturity: Option<Date>,
    /// Redemption price.
    pub redemption_price: Option<Decimal>,
    /// Yield reported by the bank.
    pub investment_yield: Option<Decimal>,
    /// Remaining quota information.
    pub availability: Option<String>,
}

impl TryFrom<Hiwfp3> for FixedPriceOffer {
    type Error = Error;

    fn try_from(v: Hiwfp3) -> Result<Self, Error> {
        Ok(Self {
            offer_id: v.festpreisangebotsnummer,
            instrument: v.wertpapierreferenz.try_into()?,
            name: v.wertpapierbezeichnung,
            group: v.wertpapiergruppe_text,
            interest_rate: v.nominalzinssatz,
            face_value: v.nennwert,
            interest_payment_day: v.zinstermin,
            minimum_purchase: v.mindestabnahmebetrag,
            quotation_unit: v
                .einheit_der_effektennotiz
                .as_deref()
                .map(QuotationUnit::try_from)
                .transpose()?,
            price: v.kurs,
            maturity: v.ende_der_laufzeit,
            redemption_price: v.einloesungskurs,
            investment_yield: v.rendite,
            availability: v.kontingentinformation,
        })
    }
}

/// Bank-local date with a time only if specified.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct IssueDate {
    /// Local business date.
    pub date: Date,
    /// Local time on that date.
    pub time: Option<Time>,
}

impl From<ZeitstempelV1> for IssueDate {
    fn from(v: ZeitstempelV1) -> Self {
        Self {
            date: v.datum,
            time: v.uhrzeit,
        }
    }
}

/// Describes how the issue price is determined.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SubscriptionProcedure {
    /// A price is determined from the order book.
    Bookbuilding,
    /// Investors bid in an auction.
    Auction,
    /// The issuer sets a fixed price.
    FixedPrice,
}

impl TryFrom<&str> for SubscriptionProcedure {
    type Error = Error;

    fn try_from(code: &str) -> Result<Self, Error> {
        match code {
            "1" => Ok(Self::Bookbuilding),
            "2" => Ok(Self::Auction),
            "3" => Ok(Self::FixedPrice),
            _ => Err(Error::Protocol("unknown subscription procedure")),
        }
    }
}

/// Describes an announced or subscribable issue.
#[derive(Debug)]
pub struct NewIssue {
    /// Instrument identifier, possibly absent before subscription is possible.
    pub instrument: Option<InstrumentReference>,
    /// Display name supplied by the bank.
    pub name: Option<String>,
    /// Current allocation or subscription stage.
    pub status: Option<IssueStatus>,
    /// Whether this issue can be subscribed to via the bank.
    pub can_subscribe: bool,
    /// Currency of issue.
    pub currency: Option<CurrencyCode>,
    /// Price determination procedure for subscriptions.
    pub procedure: Option<SubscriptionProcedure>,
    /// Whether subscription orders may specify an incentive.
    pub allows_incentive: bool,
    /// Subscription instructions.
    pub subscription_notes: Option<String>,
    /// Issuer's industry.
    pub industry: Option<String>,
    /// Bank-defined risk class.
    pub risk_class: Option<String>,
    /// Price of issue.
    pub price: Option<Amount>,
    /// Additional pricing information.
    pub price_notes: Option<String>,
    /// Bank-defined type of security.
    pub instrument_type: Option<String>,
    /// Start of the subscription period.
    pub opens: Option<IssueDate>,
    /// End of the subscription period.
    pub closes: Option<IssueDate>,
    /// Explanatory text about the subscription period.
    pub period_notes: Option<String>,
    /// Deadline for early orders.
    pub early_deadline: Option<IssueDate>,
    /// Conditions attached to early orders.
    pub early_order_notes: Option<String>,
    /// First date of trading.
    pub first_trading_day: Option<Date>,
    /// Details of the first trading day.
    pub first_trading_day_notes: Option<String>,
    /// Issue volume as reported by the bank.
    pub volume: Option<String>,
    /// Overallotment option.
    pub greenshoe: Option<String>,
    /// Quotation unit for the issue.
    pub quotation_unit: Option<QuotationUnit>,
    /// Low end of the range of issue prices.
    pub price_from: Option<Amount>,
    /// High end of the range of issue prices.
    pub price_to: Option<Amount>,
    /// Explanatory text about the price range.
    pub price_range_notes: Option<String>,
    /// Minimum subscription in units.
    pub minimum_units: Option<Decimal>,
    /// Minimum subscription in money.
    pub minimum_amount: Option<Amount>,
    /// Permitted limit increment.
    pub limit_step: Option<Decimal>,
    /// Lead underwriter.
    pub lead_manager: Option<String>,
    /// Settlement details.
    pub value_date_notes: Option<String>,
    /// Additional issue details.
    pub other_information: Option<String>,
    /// Special notices.
    pub notices: Option<String>,
    /// Bank-provided link to additional information.
    pub link: Option<String>,
    /// Trading venues for this issue.
    pub venues: Vec<TradingVenue>,
}

impl TryFrom<Hinea2> for NewIssue {
    type Error = Error;

    fn try_from(v: Hinea2) -> Result<Self, Error> {
        if v.zeichnung_moeglich && v.wertpapierreferenz.is_none() {
            return Err(Error::Protocol(
                "subscribable issue has no instrument reference",
            ));
        }
        let status = match v.emissionsstatus.as_deref() {
            None => None,
            Some("1") => Some(IssueStatus::Allocated),
            Some("2") => Some(IssueStatus::Open),
            Some("3") => Some(IssueStatus::Closed),
            Some("4") => Some(IssueStatus::Planned),
            Some(_) => return Err(Error::Protocol("unknown issue status")),
        };
        Ok(Self {
            instrument: v
                .wertpapierreferenz
                .map(InstrumentReference::try_from)
                .transpose()?,
            name: v.wertpapierbezeichnung,
            status,
            can_subscribe: v.zeichnung_moeglich,
            currency: v.emissionswaehrung,
            procedure: v
                .zeichnungsverfahren
                .as_deref()
                .map(SubscriptionProcedure::try_from)
                .transpose()?,
            allows_incentive: v.incentivemerkmal_zulaessig,
            subscription_notes: v.zeichnungserlaeuterung,
            industry: v.branche,
            risk_class: v.risikoklasse_des_wertpapiers,
            price: v.emissionspreis,
            price_notes: v.emissionspreis_erlaeuterung,
            instrument_type: v.wertpapierart_text,
            opens: v.zeichnungsfrist_von.map(Into::into),
            closes: v.zeichnungsfrist_bis.map(Into::into),
            period_notes: v.zeichnungsfrist_erlaeuterung,
            early_deadline: v.earlyorderfrist_bis.map(Into::into),
            early_order_notes: v.earlyorderfrist_bis_erlaeuterung,
            first_trading_day: v.erster_handelstag,
            first_trading_day_notes: v.erster_handelstag_erlaeuterung,
            volume: v.emissionsvolumen,
            greenshoe: v.greenshoe,
            quotation_unit: v
                .einheit_der_effektennotiz
                .as_deref()
                .map(QuotationUnit::try_from)
                .transpose()?,
            price_from: v.preisspanne_von,
            price_to: v.preisspanne_bis,
            price_range_notes: v.preisspanne_erlaeuterung,
            minimum_units: v.mindestzeichnung_stueck,
            minimum_amount: v.mindestzeichnung_betrag,
            limit_step: v.zulaessige_limitschritte,
            lead_manager: v.konsortialfuehrer,
            value_date_notes: v.angaben_zur_wertstellung,
            other_information: v.weitere_zeichnungsinformationen,
            notices: v.besondere_hinweise,
            link: v.weblink,
            venues: v
                .boersenplatzinformation
                .into_iter()
                .map(Into::into)
                .collect(),
        })
    }
}

/// Validates the optional four-digit positive limit before any exchange.
fn validate_size(size: Option<u16>) -> Result<(), Error> {
    if matches!(size, Some(0 | 10_000..)) {
        Err(Error::Protocol("page size outside 1..=9999"))
    } else {
        Ok(())
    }
}

/// The bank omits the entire trailing group when group selection is disabled.
#[derive(::serde::Deserialize, ::serde::Serialize)]
#[serde(transparent)]
struct NoGroupSelection(JobParameters);

impl SegmentPayload for NoGroupSelection {
    const TYPE: &'static str = Hiwfps3::TYPE;
    const VERSION: u16 = Hiwfps3::VERSION;
}

impl FixedPriceQuery {
    /// Rejects unadvertised groups, including when group selection is disabled.
    fn validate(&self, params: &ParsedSegment) -> Result<(), Error> {
        validate_size(self.page_size)?;
        let groups = if params.deg(3).is_none() {
            params
                .decode_as::<NoGroupSelection>()
                .map_err(Error::Decode)?;
            Vec::new()
        } else {
            params
                .decode_as::<Hiwfps3>()
                .map_err(Error::Decode)?
                .parameter_festpreisangebote
                .zulaessige_wertpapiergruppe
        };
        if self.group.as_ref().is_some_and(|g| !groups.contains(g)) {
            return Err(Error::Unsupported("instrument group not offered by bank"));
        }
        Ok(())
    }

    /// Builds the same query for the bank-issued continuation point.
    fn page(&self, cursor: Option<String>) -> Hkwfp3 {
        Hkwfp3 {
            wertpapiergruppe_text: self.group.clone(),
            maximale_anzahl_eintraege: self.page_size.map(u64::from),
            aufsetzpunkt: cursor,
        }
    }
}

impl NewIssueQuery {
    /// Checks the selected stages against the bank's allowed emission filters.
    fn validate(&self, params: Hineas2) -> Result<(), Error> {
        validate_size(self.page_size)?;
        if !self.statuses.iter().all(|&s| {
            params
                .parameter_liste_neuemissionen
                .zulaessige_emissionsfilter
                .contains(&(s as u64))
        }) {
            return Err(Error::Unsupported("issue stage not offered by bank"));
        }
        Ok(())
    }

    /// Omits the filter entirely for the bank's default selection.
    fn page(&self, depot: Option<&NationalAccount>, cursor: Option<String>) -> Hknea2 {
        Hknea2 {
            depot: depot.cloned(),
            filter_neuemissionen: (!self.statuses.is_empty()).then(|| FilterNeuemissionenV1 {
                emissionsstatus: self
                    .statuses
                    .iter()
                    .map(|&s| (s as u64).to_string())
                    .collect(),
            }),
            maximale_anzahl_eintraege: self.page_size.map(u64::from),
            aufsetzpunkt: cursor,
        }
    }
}

impl<T: Transport> Client<T> {
    /// Lists fixed-price offers, optionally limited to a bank-advertised group.
    pub fn fixed_price_offers(
        &mut self,
        query: &FixedPriceQuery,
    ) -> Operation<impl Future<Output = Result<Vec<FixedPriceOffer>, Error>>> {
        self.steps.clone().run(async move {
            let (version, _) = depot_job(self, None, "HKWFP", "HIWFPS", &[3])?;
            let params = self
                .capabilities()
                .parameter("HIWFPS", version)
                .ok_or(Error::Unsupported("missing fixed-price parameters"))?;
            query.validate(params)?;
            collect_pages::<_, _, Hiwfp3, _>(self, |cursor| query.page(cursor)).await
        })
    }

    /// Lists issues by subscription deadline, with undated announcements last.
    pub fn new_issues(
        &mut self,
        depot: Option<&AccountId>,
        query: &NewIssueQuery,
    ) -> Operation<impl Future<Output = Result<Vec<NewIssue>, Error>>> {
        self.steps.clone().run(async move {
            let (version, national) = depot_job(self, depot, "HKNEA", "HINEAS", &[2])?;
            let params = self
                .capabilities()
                .parameter("HINEAS", version)
                .ok_or(Error::Unsupported("missing new issue parameters"))?
                .decode_as()
                .map_err(Error::Decode)?;
            query.validate(params)?;
            let mut issues = collect_pages::<_, _, Hinea2, NewIssue>(self, |cursor| {
                query.page(national.as_ref(), cursor)
            })
            .await?;
            issues.sort_by_key(|row| (row.closes.is_none(), row.closes));
            Ok(issues)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FixedPriceOffer, FixedPriceQuery, InstrumentReference, IssueStatus, NewIssue,
        NewIssueQuery, SubscriptionProcedure,
    };
    use crate::{
        segments::{
            SegmentPayload,
            hi::{Hinea2, Hiwfp3},
        },
        wire::{parse_message, writer::MessageWriter},
    };

    /// Reads a single synthetic bank segment through its checked codec.
    fn fixture<P: SegmentPayload>(wire: &[u8]) -> P {
        parse_message(wire).expect("wire segment")[0]
            .decode_as()
            .expect("typed segment")
    }

    /// Encodes the client-side query with an assigned segment number.
    fn encode<P: SegmentPayload>(request: P) -> Vec<u8> {
        let mut bytes = Vec::new();
        MessageWriter::new(&mut bytes)
            .write_payload(4, None, &request)
            .expect("valid request");
        bytes
    }

    #[test]
    fn offer_queries_keep_the_advertised_group_on_continuation() {
        let params = &parse_message(b"HIWFPS:5:3:3+1+1+0+Shares:Bonds'").expect("parameters")[0];
        let no_groups = &parse_message(b"HIWFPS:5:3:3+1+1+0'").expect("parameters")[0];
        let mut query = FixedPriceQuery {
            group: Some("Bonds".into()),
            page_size: Some(9999),
        };
        query.validate(params).expect("advertised group");
        assert!(query.validate(no_groups).is_err());
        FixedPriceQuery::default()
            .validate(no_groups)
            .expect("unfiltered offers");
        let invalid =
            &parse_message(b"HIWFPS:5:3:3+1000+1+0'").expect("malformed common fields")[0];
        assert!(FixedPriceQuery::default().validate(invalid).is_err());
        assert_eq!(
            encode(query.page(Some("p:2".into()))),
            b"HKWFP:4:3+Bonds+9999+p?:2'"
        );
        query.group = Some("Bond".into());
        assert!(query.validate(params).is_err());
        query.group = None;
        query.page_size = Some(0);
        assert!(query.validate(params).is_err());
        let offer =
            FixedPriceOffer::try_from(fixture::<Hiwfp3>(b"HIWFP:6:3:4+00012+2:123456+A?+B+Bonds'"))
                .expect("fixed-price offer");
        assert_eq!(offer.offer_id, "00012");
        assert_eq!(offer.instrument, InstrumentReference::Wkn("123456".into()));
        assert_eq!(offer.name.as_deref(), Some("A+B"));
    }

    #[test]
    fn issue_queries_only_send_supported_stages_and_the_received_cursor() {
        let params = b"HINEAS:5:2:3+1+1+0+2:4'";
        let mut query = NewIssueQuery {
            statuses: [IssueStatus::Open, IssueStatus::Planned].into(),
            page_size: Some(10),
        };
        query.validate(fixture(params)).expect("allowed stages");
        assert_eq!(
            encode(query.page(None, Some("next+page".into()))),
            b"HKNEA:4:2++2:4+10+next?+page'"
        );
        query.statuses.insert(IssueStatus::Closed);
        assert!(query.validate(fixture(params)).is_err());
        query.statuses.clear();
        assert!(query.page(None, None).filter_neuemissionen.is_none());
        query.page_size = Some(10000);
        assert!(query.validate(fixture(params)).is_err());
    }

    #[test]
    fn subscribable_issues_require_a_reference_but_announcements_do_not() {
        let issue = NewIssue::try_from(fixture::<Hinea2>(b"HINEA:6:2:4++Upcoming+4+N+++N'"))
            .expect("announcement");
        assert_eq!(issue.instrument, None);
        assert_eq!(issue.status, Some(IssueStatus::Planned));
        let open = NewIssue::try_from(fixture::<Hinea2>(b"HINEA:6:2:4+3:LOCAL+Open+2+J+EUR+1+J'"))
            .expect("subscribable issue");
        assert_eq!(
            open.instrument,
            Some(InstrumentReference::Bank("LOCAL".into()))
        );
        assert_eq!(open.procedure, Some(SubscriptionProcedure::Bookbuilding));
        assert!(open.can_subscribe && open.allows_incentive);
        assert!(NewIssue::try_from(fixture::<Hinea2>(b"HINEA:6:2:4++Open+2+J+EUR+1+N'")).is_err());
    }
}
