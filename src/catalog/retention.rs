//! Bank parameter layouts advertising history and scheduling windows.
//!
//! Segment versions follow the business volume's chapter C tables. In
//! particular the document-list table specifies `HIFDLS:3`; the older
//! `HIFDLS:2` example in Formals has no such parameter group. All supported
//! chapter C parameter tables name `HKVVB` as the reference segment.

use std::slice::Iter;

use super::CatalogError;
use crate::{
    field::job::JobParameters,
    wire::{
        ParsedSegment, RawDe,
        writer::{DegWriter, MessageWriter},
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
    OrderHistory {
        /// Whether selection can be limited to the customer's own orders.
        own_orders_selectable: bool,
        /// Advertised history window.
        lookback_days: Option<HistoryDays>
    };
    /// Document list parameters.
    DocumentList {
        /// Whether an entry count may be specified.
        permits_entry_limit: bool,
        /// Advertised retention window.
        retention_days: Option<RetentionDays>
    };
    /// Parameters for the list of disputable SEPA debits.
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

/// A common BPD prefix and its business-specific parameter group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parameters<G> {
    /// Limits and security requirements for this business type.
    pub common: JobParameters,
    /// Additional fields for the advertised segment version.
    pub group: G,
}

impl<G> Parameters<G> {
    /// Decodes exactly one nonbinary group after the common prefix.
    fn read(s: &ParsedSegment) -> Result<Self, CatalogError>
    where
        G: Fields,
    {
        super::required_reference(s.reference())?;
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
    /// Frames the checked prefix and business-specific fields.
    fn write(
        &self,
        id: &str,
        version: u16,
        number: u16,
        reference: Option<u16>,
    ) -> Result<Vec<u8>, CatalogError>
    where
        G: Fields,
    {
        let reference = super::required_reference(reference)?;
        let mut out = Vec::new();
        let mut writer = MessageWriter::new(&mut out);
        let mut seg = writer
            .segment_with_reference(id, number, version, reference)
            .map_err(|_| CatalogError)?;
        self.common.write(&mut seg);
        self.group.write(&mut seg.deg())?;
        drop(seg);
        Ok(out)
    }
}

/// Shares the exact layout table between both dispatch directions.
macro_rules! layouts {
    ($($name:ident $id:literal $v:literal $group:ty;)+) => {
        /// Supported identifier and version pairs.
        pub const LAYOUTS: &[(&str, u16)] = &[$(($id, $v)),+];
        /// Version-specific BPD carrying time windows or scheduling limits.
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub enum Retention {
            $(#[doc = concat!("Parameters for `", $id, "` version ", stringify!($v), ".")]
            $name(Parameters<$group>),)+
        }
        impl Retention {
            /// Decodes a recognized body; unrelated versions return `Ok(None)`.
            pub fn decode(s: &ParsedSegment) -> Result<Option<Self>, CatalogError> {
                match (s.seg_type(), s.version()) {
                    $(($id, $v) => Ok(Some(Self::$name(Parameters::read(s)?))),)+
                    _ => Ok(None),
                }
            }
            /// Checks and serializes the parameters with the supplied header.
            pub fn encode(&self, number: u16, reference: Option<u16>) -> Result<Vec<u8>, CatalogError> {
                match self {
                    $(Self::$name(p) => p.write($id, $v, number, reference),)+
                }
            }
        }
    };
}

layouts! {
    Hicdls1 "HICDLS" 1 SepaDeletion;
    Hicsas1 "HICSAS" 1 LeadTime;
    Hicses1 "HICSES" 1 LeadTime;
    Hidsbs1 "HIDSBS" 1 DisputableDebits;
    Hifdls3 "HIFDLS" 3 DocumentList;
    Hioans2 "HIOANS" 2 Inquiry;
    Hioans3 "HIOANS" 3 Inquiry;
    Hioans4 "HIOANS" 4 Inquiry;
    Hippls1 "HIPPLS" 1 PrepaidDeletion;
    Hiwdus5 "HIWDUS" 5 RetentionDays;
    Hiwohs3 "HIWOHS" 3 OrderHistory;
    Hiwsos3 "HIWSOS" 3 Inquiry;
    Hiwsos4 "HIWSOS" 4 StatusInquiry;
    Hiwsos5 "HIWSOS" 5 StatusInquiry;
}
