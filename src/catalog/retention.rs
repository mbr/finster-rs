//! Bank parameter layouts advertising history and scheduling windows.
//!
//! Segment versions follow the business volume's chapter C tables. In
//! particular the document-list table specifies `HIFDLS:3`; the older
//! `HIFDLS:2` example in Formals has no such parameter group. All supported
//! chapter C parameter tables name `HKVVB` as the reference segment.

use std::{fmt, slice::Iter};

use ::serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as _, SeqAccess, Visitor},
    ser::{Error as _, SerializeTuple},
};

use super::CatalogError;
use crate::{
    field::job::{JobParameters, SecurityClass},
    wire::{
        ParsedSegment, RawDe,
        writer::{DegWriter, SegmentWriter},
    },
};

/// Reads or writes consecutive fields of a business-specific parameter DEG.
trait Fields: Sized {
    /// Consumes the elements belonging to this value.
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError>;
    /// Validates and emits the corresponding elements.
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError>;
}

impl Fields for bool {
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
        match input.next().map(|d| d.0.as_slice()) {
            Some(b"J") => Ok(true),
            Some(b"N") => Ok(false),
            _ => Err(CatalogError),
        }
    }
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
        out.de(if *self {
            b"J".as_slice()
        } else {
            b"N".as_slice()
        });
        Ok(())
    }
}

/// Parses the canonical `num` representation for fields up to four digits.
fn num(d: &RawDe, min: u16, max: u16) -> Result<u16, CatalogError> {
    let b = d.0.as_slice();
    if !(1..=4).contains(&b.len())
        || (b.len() > 1 && b[0] == b'0')
        || !b.iter().all(u8::is_ascii_digit)
    {
        return Err(CatalogError);
    }
    let n = b.iter().fold(0, |v, c| v * 10 + u16::from(c - b'0'));
    (min..=max).contains(&n).then_some(n).ok_or(CatalogError)
}

/// A positive retention period of at most four digits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetentionDays(pub u16);

impl Fields for RetentionDays {
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
        Ok(Self(num(input.next().ok_or(CatalogError)?, 1, 9999)?))
    }
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
        if !(1..=9999).contains(&self.0) {
            return Err(CatalogError);
        }
        out.de(self.0);
        Ok(())
    }
}

/// Accepts shortened and unshortened omissions of a trailing field.
impl<T: Fields> Fields for Option<T> {
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
        if input.as_slice().first().is_some_and(|d| d.0.is_empty()) {
            input.next();
            return Ok(None);
        }
        (input.len() != 0).then(|| T::read(input)).transpose()
    }
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
        if let Some(value) = self {
            value.write(out)?;
        }
        Ok(())
    }
}

/// Number of days into the past for which order history is available.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryDays(pub u16);
impl Fields for HistoryDays {
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
        Ok(Self(num(input.next().ok_or(CatalogError)?, 0, 999)?))
    }
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
        if self.0 > 999 {
            return Err(CatalogError);
        }
        out.de(self.0);
        Ok(())
    }
}

/// Order inquiry restrictions; an empty query list means unrestricted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InquiryLimits {
    /// Maximum age in days, when the bank limits the inquiry period.
    pub lookback_days: Option<u16>,
    /// Status query codes accepted by the bank.
    pub permitted_queries: Vec<u8>,
}
impl Fields for InquiryLimits {
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
        let lookback_days = match input.next() {
            None => None,
            Some(d) if d.0.is_empty() => None,
            Some(d) => Some(num(d, 2, 999)?),
        };
        if input.len() > 99 {
            return Err(CatalogError);
        }
        while input.as_slice().last().is_some_and(|d| d.0.is_empty()) {
            input.next_back();
        }
        let permitted_queries = input
            .map(|d| Ok(num(d, 0, 99)? as u8))
            .collect::<Result<_, CatalogError>>()?;
        Ok(Self {
            lookback_days,
            permitted_queries,
        })
    }
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
        if self.permitted_queries.len() > 99 || self.permitted_queries.iter().any(|&v| v > 99) {
            return Err(CatalogError);
        }
        if let Some(n) = self.lookback_days {
            if !(2..=999).contains(&n) {
                return Err(CatalogError);
            }
            out.de(n);
        } else if !self.permitted_queries.is_empty() {
            out.de(b"".as_slice());
        }
        for &q in &self.permitted_queries {
            out.de(u16::from(q));
        }
        Ok(())
    }
}

/// Inclusive scheduling window, in calendar days before execution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LeadTime {
    /// Minimum advance notice.
    pub minimum_days: u16,
    /// Maximum advance notice.
    pub maximum_days: u16,
}
impl Fields for LeadTime {
    fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
        let minimum_days = num(input.next().ok_or(CatalogError)?, 0, 9999)?;
        let maximum_days = num(input.next().ok_or(CatalogError)?, minimum_days, 9999)?;
        Ok(Self {
            minimum_days,
            maximum_days,
        })
    }
    fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
        if self.minimum_days > self.maximum_days || self.maximum_days > 9999 {
            return Err(CatalogError);
        }
        out.de(self.minimum_days).de(self.maximum_days);
        Ok(())
    }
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

/// Defines named parameter groups from their ordered chapter D fields.
macro_rules! groups {
    ($($(#[$doc:meta])* $name:ident { $($(#[$desc:meta])* $field:ident: $ty:ty),+ });+ $(;)?) => {$(
        $(#[$doc])* #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name { $($(#[$desc])* pub $field: $ty),+ }
        impl Fields for $name {
            fn read(input: &mut Iter<'_, RawDe>) -> Result<Self, CatalogError> {
                Ok(Self { $($field: Fields::read(input)?),+ })
            }
            fn write(&self, out: &mut DegWriter<'_>) -> Result<(), CatalogError> {
                $(self.$field.write(out)?;)+ Ok(())
            }
        }
    )+};
}

groups! {
    /// Order display or status query parameters.
    Inquiry {
        /// Whether selection can be limited to the customer's own orders.
        own_orders_selectable: bool,
        /// Historical and status restrictions.
        limits: InquiryLimits
    };
    /// Order status with optional order information on request.
    StatusInquiry {
        /// Whether selection can be limited to the customer's own orders.
        own_orders_selectable: bool,
        /// Whether the customer may request order information.
        permits_order_information: bool,
        /// Historical and status restrictions.
        limits: InquiryLimits
    };
    /// Securities order history parameters.
    #[derive(Deserialize, Serialize)]
    OrderHistory {
        /// Whether selection can be limited to the customer's own orders.
        own_orders_selectable: bool,
        /// Advertised history window.
        lookback_days: Option<HistoryDays>
    };
    /// Document list parameters.
    #[derive(Deserialize, Serialize)]
    DocumentList {
        /// Whether an entry count may be specified.
        permits_entry_limit: bool,
        /// Advertised retention window.
        retention_days: Option<RetentionDays>
    };
    /// Parameters for the list of disputable SEPA debits.
    #[derive(Deserialize, Serialize)]
    DisputableDebits {
        /// Whether an entry count may be specified.
        permits_entry_limit: bool,
        /// Whether a date range may be specified.
        permits_date_range: bool,
        /// Number of days for which debits are retained.
        retention_days: RetentionDays
    };
    /// Deletion of a standing prepaid-card load order.
    PrepaidDeletion {
        /// Number of days before execution that deletion can be ordered.
        lead_time: LeadTime,
        /// Whether deletion can be scheduled.
        permits_scheduled_deletion: bool
    };
    /// Deletion of a SEPA standing order.
    SepaDeletion {
        /// Number of days before execution that deletion can be ordered.
        lead_time: LeadTime,
        /// Whether deletion can be scheduled.
        permits_scheduled_deletion: bool,
        /// Whether order details must accompany the request.
        requires_order_data: bool
    };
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

impl<G> Parameters<G> {
    /// Decodes exactly one nonbinary group after the common prefix.
    fn read(s: &ParsedSegment) -> Result<Self, CatalogError>
    where
        G: Fields,
    {
        let common = JobParameters::read(s).map_err(|_| CatalogError)?;
        let group = s.deg(3).ok_or(CatalogError)?;
        if s.deg(4).is_some() || (0..group.0.len()).any(|i| s.is_binary(3, i)) {
            return Err(CatalogError);
        }
        let mut input = group.0.iter();
        let group = G::read(&mut input)?;
        if input.len() != 0 {
            return Err(CatalogError);
        }
        Ok(Self { common, group })
    }
    /// Writes the checked prefix and business-specific fields.
    fn write(&self, seg: &mut SegmentWriter<'_>) -> Result<(), CatalogError>
    where
        G: Fields,
    {
        self.common.write(seg);
        self.group.write(&mut seg.deg())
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
