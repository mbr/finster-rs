//! Current and historical copies of securities orders (FinTS C.4.2).

pub mod status;
#[cfg(test)]
mod tests;

use jiff::civil::{Date, Time};

use super::{Pages, has_no_entries, records};
use crate::{
    client::{
        Client, Error,
        capabilities::{AccountId, CapabilityError},
        operation::Operation,
    },
    field::{NationalAccount, schema::layouts::ZeitstempelV1},
    segments::{
        hi::{Hioan2, Hioan3, Hioan4, Hioans2, Hioans3, Hioans4, Hiwoh3, Hiwohs3},
        hk::{Hkoan2, Hkoan3, Hkoan4, Hkwoh3},
    },
    transport::Transport,
};

/// Identifies an order by one or both bank-assigned references.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OrderReference {
    /// Identifier from the original order request.
    RequestId(String),
    /// Number assigned by the order system.
    OrderNumber(String),
    /// Both identifiers were supplied.
    Both {
        /// Identifier from the original request.
        request_id: String,
        /// Number assigned by the order system.
        order_number: String,
    },
}

impl OrderReference {
    /// Rejects empty identifiers so a single-order request cannot become a list.
    pub(super) fn validate(&self) -> Result<(), Error> {
        let (id, number) = self.parts();
        if [id, number]
            .into_iter()
            .flatten()
            .any(|s| s.trim().is_empty() || s.chars().count() > 99)
        {
            return Err(Error::Protocol("invalid securities order reference"));
        }
        Ok(())
    }

    /// Returns both wire positions without changing the selection.
    pub(super) fn parts(&self) -> (Option<String>, Option<String>) {
        match self {
            Self::RequestId(s) => (Some(s.clone()), None),
            Self::OrderNumber(s) => (None, Some(s.clone())),
            Self::Both {
                request_id,
                order_number,
            } => (Some(request_id.clone()), Some(order_number.clone())),
        }
    }

    /// Requires at least one usable reference on every returned order.
    fn from_parts(request_id: Option<String>, order_number: Option<String>) -> Result<Self, Error> {
        let reference = match (request_id, order_number) {
            (Some(request_id), Some(order_number)) => Self::Both {
                request_id,
                order_number,
            },
            (Some(s), None) => Self::RequestId(s),
            (None, Some(s)) => Self::OrderNumber(s),
            (None, None) => return Err(Error::Protocol("securities order has no reference")),
        };
        reference.validate()?;
        Ok(reference)
    }
}

/// Bank-local effective date with optional time of day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrderTimestamp {
    /// Calendar date reported by the bank.
    pub date: Date,
    /// Time, when the bank provides sub-day precision.
    pub time: Option<Time>,
}

impl From<ZeitstempelV1> for OrderTimestamp {
    fn from(value: ZeitstempelV1) -> Self {
        Self {
            date: value.datum,
            time: value.uhrzeit,
        }
    }
}

/// State reported by the bank, not a local inference from execution documents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum OrderState {
    /// State unavailable.
    Unknown,
    /// Forwarded but not yet accepted.
    Queued,
    /// Accepted by the processing system.
    Accepted,
    /// Rejected by the bank.
    Rejected,
    /// Amendment pending.
    AmendmentPending,
    /// Cancellation pending.
    CancellationPending,
    /// Executed in full.
    Executed,
    /// Executed in part.
    PartiallyExecuted,
    /// Settlement reported.
    Settled,
    /// Cancelled at the customer's request.
    CancelledByCustomer,
    /// Cancelled by the institution or venue.
    CancelledByInstitution,
    /// Validity period ended.
    Expired,
}

impl TryFrom<&str> for OrderState {
    type Error = Error;
    fn try_from(s: &str) -> Result<Self, Error> {
        Ok(match s {
            "0" => Self::Unknown,
            "1" => Self::Queued,
            "2" => Self::Accepted,
            "3" => Self::Rejected,
            "4" => Self::AmendmentPending,
            "5" => Self::CancellationPending,
            "6" => Self::Executed,
            "7" => Self::PartiallyExecuted,
            "8" => Self::Settled,
            "9" => Self::CancelledByCustomer,
            "10" => Self::CancelledByInstitution,
            "11" => Self::Expired,
            _ => return Err(Error::Protocol("unknown securities order state")),
        })
    }
}

/// Original bytes of a bank-supplied document, distinguished by SWIFT profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SwiftDocument {
    /// MT 502 SRG 2002 order copy (`/COPY`).
    Mt502Srg2002(Vec<u8>),
    /// FinTS extended MT 502 SRG 2002 order copy (`/COPY`).
    Mt502ExtendedSrg2002(Vec<u8>),
    /// MT 513 SRG 1998 execution advice.
    Mt513Srg1998(Vec<u8>),
    /// MT 515 SRG 1998 settlement statement.
    Mt515Srg1998(Vec<u8>),
}

/// One copy of an order or partial execution, as of the reported timestamp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderCopy {
    /// Identifiers to retain for subsequent inquiries.
    pub reference: OrderReference,
    /// SWIFT order copy in its original encoding.
    pub document: SwiftDocument,
    /// State at the effective timestamp, if reported.
    pub state: Option<OrderState>,
    /// Whether the order was split.
    pub split: bool,
    /// Effective timestamp when reported.
    pub effective: Option<OrderTimestamp>,
}

/// Current order and depot-specific information.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListedOrder {
    /// Depot to which the order belongs.
    pub depot: NationalAccount,
    /// Most recent order copy.
    pub order: OrderCopy,
    /// Whether amendment is possible, when reported.
    pub amendable: Option<bool>,
}

/// Filters for an order listing; without a reference the bank lists open orders.
#[derive(Clone, Debug, Default)]
pub struct OrderSelection {
    /// Limit to one specific order.
    pub reference: Option<OrderReference>,
    /// Limit to orders placed by the authenticated user.
    pub own_orders_only: bool,
    /// Include orders from all authorized depots.
    pub all_depots: bool,
}

/// Maps identical display records while keeping the negotiated MT 502 profile.
macro_rules! listed_order {
    ($payload:ty, $profile:ident) => {
        impl TryFrom<$payload> for ListedOrder {
            type Error = Error;
            fn try_from(row: $payload) -> Result<Self, Error> {
                Ok(Self {
                    depot: row.depot,
                    amendable: row.order_aenderbar,
                    order: OrderCopy {
                        reference: OrderReference::from_parts(
                            row.auftragsidentifikation,
                            row.ordernummer,
                        )?,
                        document: SwiftDocument::$profile(row.wertpapierorder),
                        state: row
                            .wertpapierorderstatus
                            .as_deref()
                            .map(OrderState::try_from)
                            .transpose()?,
                        split: row.ordersplitt,
                        effective: row.gueltigkeitszeitpunkt.map(Into::into),
                    },
                })
            }
        }
    };
}
listed_order!(Hioan2, Mt502Srg2002);
listed_order!(Hioan3, Mt502Srg2002);
listed_order!(Hioan4, Mt502ExtendedSrg2002);

/// Requests one display page, decoding the version paired with the request.
macro_rules! display_page {
    ($client:expr, $request:expr, $reply:ty) => {{
        let response = $client.exchange($request).await?;
        let rows = records::<$reply>(&response)?
            .into_iter()
            .map(ListedOrder::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        (response, rows)
    }};
}

impl<T: Transport> Client<T> {
    /// Lists current order copies, following continuation points automatically.
    pub fn securities_orders(
        &mut self,
        depot_id: &AccountId,
        selection: &OrderSelection,
    ) -> Operation<impl Future<Output = Result<Vec<ListedOrder>, Error>>> {
        self.steps.clone().run(async move {
            let caps = self.capabilities();
            let supported: &[u16] = if selection.own_orders_only {
                &[3, 4]
            } else {
                &[2, 3, 4]
            };
            let version = caps.negotiate(depot_id, "HKOAN", "HIOANS", supported)?;
            let parameter = caps
                .parameter("HIOANS", version)
                .ok_or(CapabilityError::Unsupported)?;
            let group = match version {
                2 => {
                    parameter
                        .decode_as::<Hioans2>()
                        .map_err(Error::Decode)?
                        .0
                        .group
                }
                3 => {
                    parameter
                        .decode_as::<Hioans3>()
                        .map_err(Error::Decode)?
                        .0
                        .group
                }
                4 => {
                    parameter
                        .decode_as::<Hioans4>()
                        .map_err(Error::Decode)?
                        .0
                        .group
                }
                _ => return Err(Error::Unsupported("unsupported securities listing version")),
            };
            if selection.own_orders_only && !group.own_orders_selectable {
                return Err(Error::Unsupported("own-order selection not offered"));
            }
            let depot = caps
                .account(depot_id)?
                .account
                .clone()
                .ok_or(CapabilityError::MissingIdentifiers)?;
            if let Some(reference) = &selection.reference {
                reference.validate()?;
            }
            let mut pages = Pages::default();
            let mut point = None;
            let mut orders = Vec::new();
            loop {
                let (auftragsidentifikation, ordernummer) = selection
                    .reference
                    .as_ref()
                    .map(OrderReference::parts)
                    .unwrap_or_default();
                let (response, rows) = match version {
                    2 => display_page!(
                        self,
                        Hkoan2 {
                            depot: depot.clone(),
                            alle_depots: selection.all_depots,
                            auftragsidentifikation,
                            ordernummer,
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: point
                        },
                        Hioan2
                    ),
                    3 => display_page!(
                        self,
                        Hkoan3 {
                            depot: depot.clone(),
                            alle_depots: selection.all_depots,
                            nur_selbst_erteilte_auftraege: selection.own_orders_only,
                            auftragsidentifikation,
                            ordernummer,
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: point
                        },
                        Hioan3
                    ),
                    4 => display_page!(
                        self,
                        Hkoan4 {
                            depot: depot.clone(),
                            alle_depots: selection.all_depots,
                            nur_selbst_erteilte_auftraege: selection.own_orders_only,
                            auftragsidentifikation,
                            ordernummer,
                            maximale_anzahl_eintraege: None,
                            aufsetzpunkt: point
                        },
                        Hioan4
                    ),
                    _ => return Err(Error::Unsupported("unsupported securities listing version")),
                };
                if rows.is_empty() && !has_no_entries(&response) {
                    return Err(Error::Protocol("missing securities order listing"));
                }
                if !selection.all_depots && rows.iter().any(|row| row.depot != depot) {
                    return Err(Error::Protocol("order listing returned a different depot"));
                }
                orders.extend(rows);
                point = pages.next(&response)?;
                if point.is_none() {
                    return Ok(orders);
                }
            }
        })
    }

    /// Retrieves historical copies including individual splits, in bank order.
    pub fn securities_order_history(
        &mut self,
        depot_id: &AccountId,
        reference: &OrderReference,
        all_depots: bool,
    ) -> Operation<impl Future<Output = Result<Vec<OrderCopy>, Error>>> {
        self.steps.clone().run(async move {
            reference.validate()?;
            let caps = self.capabilities();
            let version = caps.negotiate(depot_id, "HKWOH", "HIWOHS", &[3])?;
            caps.parameter("HIWOHS", version)
                .ok_or(CapabilityError::Unsupported)?
                .decode_as::<Hiwohs3>()
                .map_err(Error::Decode)?;
            let depot = caps
                .account(depot_id)?
                .account
                .clone()
                .ok_or(CapabilityError::MissingIdentifiers)?;
            let mut pages = Pages::default();
            let mut point = None;
            let mut orders = Vec::new();
            loop {
                let (auftragsidentifikation, ordernummer) = reference.parts();
                let response = self
                    .exchange(Hkwoh3 {
                        depot: depot.clone(),
                        alle_depots: all_depots,
                        auftragsidentifikation,
                        ordernummer,
                        maximale_anzahl_eintraege: None,
                        aufsetzpunkt: point,
                    })
                    .await?;
                let rows = records::<Hiwoh3>(&response)?;
                if rows.is_empty() && !has_no_entries(&response) {
                    return Err(Error::Protocol("missing securities order history"));
                }
                for row in rows {
                    orders.push(OrderCopy::try_from(row)?);
                }
                point = pages.next(&response)?;
                if point.is_none() {
                    return Ok(orders);
                }
            }
        })
    }
}

impl TryFrom<Hiwoh3> for OrderCopy {
    type Error = Error;
    fn try_from(row: Hiwoh3) -> Result<Self, Error> {
        Ok(Self {
            reference: OrderReference::from_parts(row.auftragsidentifikation, row.ordernummer)?,
            document: SwiftDocument::Mt502Srg2002(row.wertpapierorder),
            state: Some(OrderState::try_from(row.wertpapierorderstatus.as_str())?),
            split: row.ordersplitt,
            effective: row.gueltigkeitszeitpunkt.map(Into::into),
        })
    }
}
