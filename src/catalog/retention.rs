//! Bank parameter layouts advertising history and scheduling windows.
//!
//! Segment versions follow the business volume's chapter C tables. In
//! particular the document-list table specifies `HIFDLS:3`; the older
//! `HIFDLS:2` example in Formals has no such parameter group. All supported
//! chapter C parameter tables name `HKVVB` as the reference segment.

use std::fmt;

use ::serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as _, SeqAccess, Visitor},
    ser::{Error as _, SerializeTuple},
};

use super::CatalogError;
use crate::field::job::{JobParameters, SecurityClass};

/// A positive retention period of at most four digits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetentionDays(pub u16);

/// Number of days into the past for which order history is available.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryDays(pub u16);

/// Order inquiry restrictions; an empty query list means unrestricted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InquiryLimits {
    /// Maximum age in days, when the bank limits the inquiry period.
    pub lookback_days: Option<u16>,
    /// Status query codes accepted by the bank.
    pub permitted_queries: Vec<u8>,
}

/// Inclusive scheduling window, in calendar days before execution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LeadTime {
    /// Minimum advance notice.
    pub minimum_days: u16,
    /// Maximum advance notice.
    pub maximum_days: u16,
}

/// Checks a bounded scalar before either emitting or accepting it.
macro_rules! bounded_days {
    ($name:ident, $range:expr) => {
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                if !($range).contains(&self.0) {
                    return Err(S::Error::custom(CatalogError));
                }
                serializer.serialize_u16(self.0)
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let n = u16::deserialize(deserializer)?;
                ($range)
                    .contains(&n)
                    .then_some(Self(n))
                    .ok_or_else(|| D::Error::custom(CatalogError))
            }
        }
    };
}

bounded_days!(RetentionDays, 1..=9999);
bounded_days!(HistoryDays, 0..=999);

/// Order display or status query parameters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inquiry {
    /// Whether selection can be limited to the customer's own orders.
    pub own_orders_selectable: bool,
    /// Historical and status restrictions.
    pub limits: InquiryLimits,
}

/// Order status with optional order information on request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatusInquiry {
    /// Whether selection can be limited to the customer's own orders.
    pub own_orders_selectable: bool,
    /// Whether the customer may request order information.
    pub permits_order_information: bool,
    /// Historical and status restrictions.
    pub limits: InquiryLimits,
}

/// Securities order history parameters.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OrderHistory {
    /// Whether selection can be limited to the customer's own orders.
    pub own_orders_selectable: bool,
    /// Advertised history window.
    pub lookback_days: Option<HistoryDays>,
}

/// Document list parameters.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DocumentList {
    /// Whether an entry count may be specified.
    pub permits_entry_limit: bool,
    /// Advertised retention window.
    pub retention_days: Option<RetentionDays>,
}

/// Parameters for the list of disputable SEPA debits.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DisputableDebits {
    /// Whether an entry count may be specified.
    pub permits_entry_limit: bool,
    /// Whether a date range may be specified.
    pub permits_date_range: bool,
    /// Number of days for which debits are retained.
    pub retention_days: RetentionDays,
}

/// Deletion of a standing prepaid-card load order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrepaidDeletion {
    /// Number of days before execution that deletion can be ordered.
    pub lead_time: LeadTime,
    /// Whether deletion can be scheduled.
    pub permits_scheduled_deletion: bool,
}

/// Deletion of a SEPA standing order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SepaDeletion {
    /// Number of days before execution that deletion can be ordered.
    pub lead_time: LeadTime,
    /// Whether deletion can be scheduled.
    pub permits_scheduled_deletion: bool,
    /// Whether order details must accompany the request.
    pub requires_order_data: bool,
}

/// Maps a scheduling window and any following flags into a flat tuple.
macro_rules! scheduling_serde {
    ($name:ident $(, $lead:ident; $($flag:ident),+)?) => {
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let lead = self$(.$lead)?;
                if lead.minimum_days > lead.maximum_days || lead.maximum_days > 9999 {
                    return Err(S::Error::custom(CatalogError));
                }
                (lead.minimum_days, lead.maximum_days, $($(self.$flag,)+)?).serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (minimum_days, maximum_days, $($($flag,)+)?) = Deserialize::deserialize(deserializer)?;
                if minimum_days > maximum_days || maximum_days > 9999 {
                    return Err(D::Error::custom(CatalogError));
                }
                let lead = LeadTime { minimum_days, maximum_days };
                $(let lead = Self { $lead: lead, $($flag),+ };)?
                Ok(lead)
            }
        }
    };
}

scheduling_serde!(LeadTime);
scheduling_serde!(PrepaidDeletion, lead_time; permits_scheduled_deletion);
scheduling_serde!(SepaDeletion, lead_time; permits_scheduled_deletion, requires_order_data);

/// Reads the remaining fixed-width schema positions, including omissions.
fn inquiry_limits<'de, A: SeqAccess<'de>>(mut seq: A) -> Result<InquiryLimits, A::Error> {
    let lookback_days: Option<u16> = seq.next_element()?.flatten();
    if lookback_days.is_some_and(|days| !(2..=999).contains(&days)) {
        return Err(A::Error::custom(CatalogError));
    }
    let mut permitted_queries = Vec::new();
    let mut omitted = false;
    while let Some(query) = seq.next_element::<Option<u8>>()? {
        match query {
            Some(n @ 0..=99) if !omitted && permitted_queries.len() < 99 => {
                permitted_queries.push(n)
            }
            None => omitted = true,
            _ => return Err(A::Error::custom(CatalogError)),
        }
    }
    Ok(InquiryLimits {
        lookback_days,
        permitted_queries,
    })
}

/// Maps shared inquiry restrictions after the layout-specific flag prefix.
macro_rules! inquiry_serde {
    ($name:ident, $flags:literal, $($flag:ident),+) => {
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let limits = &self.limits;
                if limits.lookback_days.is_some_and(|days| !(2..=999).contains(&days))
                    || limits.permitted_queries.len() > 99
                    || limits.permitted_queries.iter().any(|q| *q > 99) {
                    return Err(S::Error::custom(CatalogError));
                }
                let mut tuple = serializer.serialize_tuple($flags + 1 + limits.permitted_queries.len())?;
                $(tuple.serialize_element(&self.$flag)?;)+
                tuple.serialize_element(&limits.lookback_days)?;
                for query in &limits.permitted_queries {
                    tuple.serialize_element(query)?;
                }
                tuple.end()
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                /// Reads the flag prefix before the bounded list of queries.
                struct InquiryVisitor;
                impl<'de> Visitor<'de> for InquiryVisitor {
                    type Value = $name;
                    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                        f.write_str("order inquiry parameters")
                    }
                    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<$name, A::Error> {
                        Ok($name {
                            $($flag: seq.next_element()?.ok_or_else(|| A::Error::custom(CatalogError))?,)+
                            limits: inquiry_limits(seq)?,
                        })
                    }
                }
                deserializer.deserialize_tuple($flags + 1 + 99, InquiryVisitor)
            }
        }
    };
}

inquiry_serde!(Inquiry, 1, own_orders_selectable);
inquiry_serde!(
    StatusInquiry,
    2,
    own_orders_selectable,
    permits_order_information
);

/// A common BPD prefix and its business-specific parameter group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parameters<G> {
    /// Limits and security requirements for this business type.
    pub common: JobParameters,
    /// Additional fields for the advertised segment version.
    pub group: G,
}

impl<G: Serialize> Serialize for Parameters<G> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (max, signatures, class): (_, _, SecurityClass) = self.common.into();
        (max, signatures, class, &self.group).serialize(serializer)
    }
}

impl<'de, G: Deserialize<'de>> Deserialize<'de> for Parameters<G> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (max, signatures, class, group) = Deserialize::deserialize(deserializer)?;
        let common = JobParameters::new(max, signatures, class).map_err(D::Error::custom)?;
        Ok(Self { common, group })
    }
}

super::layouts! {
    reference = true;
    Hicdls1, "HICDLS", 1, Parameters<SepaDeletion>;
    Hicsas1, "HICSAS", 1, Parameters<LeadTime>;
    Hicses1, "HICSES", 1, Parameters<LeadTime>;
    Hidsbs1, "HIDSBS", 1, Parameters<DisputableDebits>;
    Hifdls3, "HIFDLS", 3, Parameters<DocumentList>;
    Hioans2, "HIOANS", 2, Parameters<Inquiry>;
    Hioans3, "HIOANS", 3, Parameters<Inquiry>;
    Hioans4, "HIOANS", 4, Parameters<Inquiry>;
    Hippls1, "HIPPLS", 1, Parameters<PrepaidDeletion>;
    Hiwdus5, "HIWDUS", 5, Parameters<RetentionDays>;
    Hiwohs3, "HIWOHS", 3, Parameters<OrderHistory>;
    Hiwsos3, "HIWSOS", 3, Parameters<Inquiry>;
    Hiwsos4, "HIWSOS", 4, Parameters<StatusInquiry>;
    Hiwsos5, "HIWSOS", 5, Parameters<StatusInquiry>;
}
