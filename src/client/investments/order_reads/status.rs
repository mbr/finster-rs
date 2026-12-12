//! Reads securities order status and partial executions (FinTS C.4.2.2).

use jiff::{SignedDuration, civil::Date};

use super::{OrderReference, OrderState, OrderTimestamp, SwiftDocument};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, CapabilityError},
        investments::{Pages, has_no_entries, records},
        operation::Operation,
    },
    field::{NationalAccount, catalog::retention::Inquiry, schema::layouts::AuftragsfilterV3},
    segments::{
        hi::{Hiwso3, Hiwsos3},
        hk::Hkwso3,
    },
    transport::Transport,
};

/// Selection criteria held constant across all pages of an inquiry.
#[derive(Clone, Debug, Default)]
pub struct OrderStatusRequest {
    /// Include orders for all authorized depots, not just the selected depot.
    pub all_depots: bool,
    /// Ask for available execution and settlement documents.
    pub include_documents: bool,
    /// Limit results to orders placed by this user.
    pub own_orders_only: bool,
    /// Select a specific order by either or both bank references.
    pub reference: Option<OrderReference>,
    /// Inclusive start of the inquiry period.
    pub from: Option<Date>,
    /// Inclusive end of the inquiry period.
    pub through: Option<Date>,
    /// Match any listed state; an empty selection imposes no state filter.
    pub states: Vec<OrderState>,
    /// Maximum records per page, not a limit on the combined result.
    pub page_size: Option<u16>,
}

impl OrderStatusRequest {
    /// Checks the requested selection against wire and bank restrictions.
    fn validate(&self, params: &Inquiry, today: Date) -> Result<(), Error> {
        if let Some(reference) = &self.reference {
            reference.validate()?;
        }
        if self.own_orders_only && !params.own_orders_selectable {
            return Err(Error::Unsupported(
                "bank does not allow an own-orders filter",
            ));
        }
        if self.states.len() > 9 || self.states.iter().any(|s| *s as u8 == 0) {
            return Err(Error::Protocol("invalid order status filter"));
        }
        let allowed = &params.limits.permitted_queries;
        if !allowed.is_empty() && self.states.iter().any(|s| !allowed.contains(&(*s as u8))) {
            return Err(Error::Unsupported("order status filter not advertised"));
        }
        if self.page_size.is_some_and(|n| !(1..=9999).contains(&n)) {
            return Err(Error::Protocol("order status page size outside 1..=9999"));
        }
        if self
            .from
            .zip(self.through)
            .is_some_and(|(start, end)| start > end)
        {
            return Err(Error::Protocol("inverted order status period"));
        }
        if let Some(days) = params.limits.lookback_days {
            let limit = SignedDuration::from_hours(i64::from(days) * 24);
            if [self.from, self.through]
                .into_iter()
                .flatten()
                .any(|date| date.duration_until(today) > limit)
            {
                return Err(Error::Unsupported(
                    "order status period exceeds bank history window",
                ));
            }
        }
        Ok(())
    }

    /// Builds a request for the selected depot using the bank's opaque cursor.
    fn page(&self, depot: &NationalAccount, cursor: Option<String>) -> Hkwso3 {
        let (id, number) = self
            .reference
            .as_ref()
            .map(OrderReference::parts)
            .unwrap_or_default();
        Hkwso3 {
            depot: depot.clone(),
            alle_depots: self.all_depots,
            weitere_informationen_gewuenscht: self.include_documents,
            nur_selbst_erteilte_auftraege: self.own_orders_only,
            auftragsidentifikation: id,
            ordernummer: number,
            zeitraum_von: self.from,
            zeitraum_bis: self.through,
            auftragsfilter: (!self.states.is_empty()).then(|| AuftragsfilterV3 {
                status: self.states.iter().map(|s| (*s as u8).to_string()).collect(),
            }),
            maximale_anzahl_eintraege: self.page_size.map(u64::from),
            aufsetzpunkt: cursor,
        }
    }
}

/// One bank record for an order or partial execution, in delivery order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderStatus {
    /// Depot to which the reported order belongs.
    pub depot: NationalAccount,
    /// Bank identifier(s) for this order.
    pub reference: OrderReference,
    /// Order state at the time of this report.
    pub state: OrderState,
    /// Whether the bank split the order.
    pub split: bool,
    /// Whether the bank permits an amendment.
    pub amendable: bool,
    /// Time of provisional booking, if reported.
    pub reserved_at: Option<OrderTimestamp>,
    /// Validity timestamp, if reported.
    pub valid_until: Option<OrderTimestamp>,
    /// Unmodified execution notice.
    pub execution: Option<SwiftDocument>,
    /// Unmodified settlement statement.
    pub settlement: Option<SwiftDocument>,
}

impl TryFrom<Hiwso3> for OrderStatus {
    type Error = Error;

    fn try_from(row: Hiwso3) -> Result<Self, Error> {
        Ok(Self {
            depot: row.depot,
            reference: OrderReference::from_parts(row.auftragsidentifikation, row.ordernummer)?,
            state: OrderState::try_from(row.wertpapierorderstatus.as_str())?,
            split: row.ordersplitt,
            amendable: row.order_aenderbar,
            reserved_at: row.vormerkungszeitpunkt.map(OrderTimestamp::from),
            valid_until: row.gueltigkeitszeitpunkt.map(OrderTimestamp::from),
            execution: row.ausfuehrungsanzeige.map(SwiftDocument::Mt513Srg1998),
            settlement: row.wertpapierabrechnung.map(SwiftDocument::Mt515Srg1998),
        })
    }
}

impl<T: Transport> Client<T> {
    /// Retrieves all matching order records without coalescing partial fills
    /// or corrected documents. Requires a valid depot even for all-depot reads.
    pub fn order_status(
        &mut self,
        account: &AccountId,
        query: &OrderStatusRequest,
    ) -> Operation<impl Future<Output = Result<Vec<OrderStatus>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            caps.negotiate(account, "HKWSO", "HIWSOS", &[3])?;
            let params = caps
                .parameter("HIWSOS", 3)
                .ok_or(CapabilityError::Unsupported)?
                .decode_as::<Hiwsos3>()
                .map_err(Error::Decode)?;
            query.validate(&params.0.group, crate::client::banking_now()?.date())?;
            let depot = caps
                .account(account)?
                .account
                .clone()
                .ok_or(CapabilityError::MissingIdentifiers)?;
            let mut pages = Pages::default();
            let mut rows = Vec::new();
            let mut cursor = None;
            loop {
                let result = self.exchange(query.page(&depot, cursor)).await?;
                let page = records::<Hiwso3>(&result)?;
                if page.is_empty() && !has_no_entries(&result) {
                    return Err(Error::Protocol("missing securities order status"));
                }
                for row in page {
                    if !query.all_depots && row.depot != depot {
                        return Err(Error::Protocol("order status returned for another depot"));
                    }
                    rows.push(OrderStatus::try_from(row)?);
                }
                cursor = pages.next(&result)?;
                if cursor.is_none() {
                    return Ok(rows);
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{OrderState, OrderStatus, OrderStatusRequest, SwiftDocument};
    use crate::{
        parse_message,
        segments::hi::{Hiwso3, Hiwsos3},
        wire::writer::MessageWriter,
    };

    /// Exercises the typed wire layouts using synthetic, non-text documents.
    #[test]
    fn status_documents_and_resume_point_keep_their_positions() {
        let wire = b"HIWSO:4:3:3+123::280:12345678+8+N+N+R+O+++@3@+\xff'+@2@\x00?'";
        let row = parse_message(wire).expect("framing")[0]
            .decode_as::<Hiwso3>()
            .expect("status row");
        let status = OrderStatus::try_from(row).expect("status result");
        assert!(
            matches!(status.execution,Some(SwiftDocument::Mt513Srg1998(data)) if data == b"+\xff'")
        );
        assert!(
            matches!(status.settlement,Some(SwiftDocument::Mt515Srg1998(data)) if data == b"\x00?")
        );
        let query = OrderStatusRequest {
            states: vec![status.state],
            reference: Some(status.reference),
            page_size: Some(12),
            include_documents: true,
            ..Default::default()
        };
        let mut output = Vec::new();
        MessageWriter::new(&mut output)
            .write_payload(3, None, &query.page(&status.depot, Some("A+B".into())))
            .expect("request");
        assert_eq!(
            output,
            b"HKWSO:3:3+123::280:12345678+N+J+N+R+O+++8+12+A?+B'"
        );
    }

    /// Checks restrictions before sending any page.
    #[test]
    fn bank_restrictions_and_missing_references_are_rejected() {
        let params = parse_message(b"HIWSOS:4:3:1+1+1+1+N:10:7'").expect("framing")[0]
            .decode_as::<Hiwsos3>()
            .expect("parameters")
            .0
            .group;
        let today = "2025-01-21".parse().expect("date");
        let mut query = OrderStatusRequest {
            states: vec![OrderState::try_from("7").expect("partial fill")],
            ..Default::default()
        };
        query.validate(&params, today).expect("permitted state");
        query
            .states
            .push(OrderState::try_from("8").expect("settled"));
        assert!(query.validate(&params, today).is_err());
        query.states.clear();
        query.from = Some("2025-01-10".parse().expect("date"));
        assert!(query.validate(&params, today).is_err());
        let row = parse_message(b"HIWSO:4:3:3+123::280:12345678+2+N+J'").expect("framing")[0]
            .decode_as::<Hiwso3>()
            .expect("structurally valid row");
        assert!(OrderStatus::try_from(row).is_err());
    }
}
