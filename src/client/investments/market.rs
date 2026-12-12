//! Securities market data and discovery. These queries never submit an order.

use super::{InstrumentReference, Pages, has_no_entries, records};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, CapabilityError},
        operation::Operation,
    },
    field::{
        NationalAccount,
        schema::layouts::{ParameterWertpapierreferenznummernV2, WertpapiergruppenV1},
    },
    segments::{
        SegmentPayload,
        hi::{Hiwpr3, Hiwprs3},
        hk::Hkwpr3,
    },
    transport::Transport,
};

pub mod details;
pub mod discovery;
pub mod quotes;

/// Geographic restriction on matching trading venues.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Region {
    /// Search without a geographic restriction.
    #[default]
    Any,
    /// Restrict to domestic venues as defined by the bank.
    Domestic,
    /// Restrict to foreign venues.
    Foreign,
}

/// Selection criteria for a securities reference search.
#[derive(Clone, Debug, Default)]
pub struct ReferenceSearch {
    /// Instrument name or partial name.
    pub name: Option<String>,
    /// Geographic restriction on trading venues.
    pub region: Region,
    /// Securities groups named in the bank parameters.
    pub groups: Vec<String>,
    /// Include only the bank's standard offerings.
    pub standard_offers_only: bool,
    /// Include only new issues.
    pub new_issues_only: bool,
    /// Market identifier code advertised by the bank.
    pub venue: Option<String>,
    /// Maximum entries per bank response, not a limit on the combined result.
    pub page_size: Option<u16>,
}

impl ReferenceSearch {
    /// Applies restrictions from the bank before building the first page.
    fn validate(&self, p: &ParameterWertpapierreferenznummernV2) -> Result<(), Error> {
        if self.name.is_some() && !p.suchbegriff_erlaubt
            || self.region != Region::Any && !p.region_erlaubt
            || self.standard_offers_only && !p.standardangebot_erlaubt
            || self.new_issues_only && !p.neuemissionen_erlaubt
        {
            return Err(Error::Unsupported(
                "bank does not allow the requested reference search filter",
            ));
        }
        if self
            .groups
            .iter()
            .any(|g| !p.zulaessige_wertpapiergruppe.contains(g))
            || self.venue.as_ref().is_some_and(|venue| {
                !p.zulaessige_boersenplaetze
                    .as_ref()
                    .is_some_and(|venues| venues.split(';').any(|v| v == venue))
            })
        {
            return Err(Error::Unsupported(
                "venue or instrument group not advertised by bank",
            ));
        }
        if self.page_size.is_some_and(|n| !(1..=9999).contains(&n)) {
            return Err(Error::Protocol("page size outside 1..=9999"));
        }
        Ok(())
    }

    /// Repeats the same query with only the bank cursor changed.
    fn page(&self, cursor: Option<String>) -> Hkwpr3 {
        Hkwpr3 {
            wertpapierbezeichnung_suchbegriff: self.name.clone(),
            region: match self.region {
                Region::Any => "0",
                Region::Domestic => "1",
                Region::Foreign => "2",
            }
            .into(),
            wertpapiergruppen: (!self.groups.is_empty()).then(|| WertpapiergruppenV1 {
                wertpapiergruppe_text: self.groups.clone(),
            }),
            nur_standardangebot: self.standard_offers_only,
            nur_neuemissionen: self.new_issues_only,
            boersenplatz: self.venue.clone(),
            maximale_anzahl_eintraege: self.page_size.map(u64::from),
            aufsetzpunkt: cursor,
        }
    }
}

/// One matching instrument, including all references returned together by the bank.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstrumentMatch {
    /// Bank-supplied instrument name.
    pub name: String,
    /// Identifiers for the same instrument in different schemes.
    pub identifiers: Vec<InstrumentReference>,
    /// Master data is available for this instrument.
    pub has_master_data: bool,
    /// Quote data is available for this instrument.
    pub has_quotes: bool,
    /// Additional instrument information is available.
    pub has_information: bool,
}

impl TryFrom<Hiwpr3> for InstrumentMatch {
    type Error = Error;

    fn try_from(row: Hiwpr3) -> Result<Self, Error> {
        Ok(Self {
            name: row.wertpapierbezeichnung,
            identifiers: row
                .wertpapierreferenz
                .into_iter()
                .map(InstrumentReference::try_from)
                .collect::<Result<_, _>>()?,
            has_master_data: row.stammdaten_lieferbar,
            has_quotes: row.kursdaten_lieferbar,
            has_information: row.wertpapierinformationen_lieferbar,
        })
    }
}

/// Authorizes the query for exactly the depot to be encoded, or as a general job.
fn depot_job<T: Transport>(
    client: &Client<T>,
    depot: Option<&AccountId>,
    order: &str,
    parameter: &str,
    versions: &[u16],
) -> Result<(u16, Option<NationalAccount>), Error> {
    client.ensure_active()?;
    let caps = client.capabilities();
    if let Some(id) = depot {
        let version = caps.negotiate(id, order, parameter, versions)?;
        let account = caps
            .account(id)?
            .account
            .clone()
            .ok_or(CapabilityError::MissingIdentifiers)?;
        Ok((version, Some(account)))
    } else {
        Ok((caps.negotiate_general(order, parameter, versions)?, None))
    }
}

/// Validates the current page before following any bank cursor.
fn accept_page<R: SegmentPayload, Item: TryFrom<R, Error = Error>>(
    pages: &mut Pages,
    response: &crate::dialog::request::ResponseSegments,
    items: &mut Vec<Item>,
) -> Result<Option<String>, Error> {
    let rows = records::<R>(response)?;
    let cursor = pages.next(response)?;
    if rows.is_empty() && (!has_no_entries(response) || cursor.is_some()) {
        return Err(Error::Protocol("missing securities query results"));
    }
    for row in rows {
        items.push(Item::try_from(row)?);
    }
    Ok(cursor)
}

/// Collects one correlated record per instrument from a paginated read job.
async fn collect_pages<T, P, R, Item>(
    client: &mut Client<T>,
    page: impl Fn(Option<String>) -> P,
) -> Result<Vec<Item>, Error>
where
    T: Transport,
    P: SegmentPayload,
    R: SegmentPayload,
    Item: TryFrom<R, Error = Error>,
{
    let mut pages = Pages::default();
    let mut cursor = None;
    let mut items = Vec::new();
    loop {
        let response = client.exchange(page(cursor)).await?;
        cursor = accept_page::<R, Item>(&mut pages, &response, &mut items)?;
        if cursor.is_none() {
            return Ok(items);
        }
    }
}

impl<T: Transport> Client<T> {
    /// Searches for instruments and follows bank continuation points automatically.
    pub fn reference_numbers(
        &mut self,
        search: &ReferenceSearch,
    ) -> Operation<impl Future<Output = Result<Vec<InstrumentMatch>, Error>>> {
        self.steps.clone().run(async move {
            let (version, _) = depot_job(self, None, "HKWPR", "HIWPRS", &[3])?;
            let p = self
                .capabilities()
                .parameter("HIWPRS", version)
                .ok_or(Error::Unsupported("missing securities search parameters"))?
                .decode_as::<Hiwprs3>()
                .map_err(Error::Decode)?;
            search.validate(&p.parameter_wertpapierreferenznummern)?;
            collect_pages::<_, _, Hiwpr3, _>(self, |cursor| search.page(cursor)).await
        })
    }
}

#[cfg(test)]
mod tests;
