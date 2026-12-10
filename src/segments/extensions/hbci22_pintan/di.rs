//! Bank replies and job parameters from HBCI 2.2 PIN/TAN VI.6.

use ::serde::{Deserialize, Serialize};

mod pin_rules;
pub mod tan_list;

/// Advertises which jobs can use PIN/TAN and which require a TAN per signature.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Dipins1 {
    /// Maximum number of jobs per message.
    #[serde(with = "max_jobs")]
    pub max_jobs: u16,
    /// Minimum number of signatures per job.
    #[serde(with = "min_signatures")]
    pub min_signatures: u8,
    /// Supported jobs in their advertised order.
    #[serde(with = "pin_rules")]
    pub orders: Vec<crate::field::security::pins::OrderRule>,
}

layout!(Dipins1, "DIPINS", true);

/// Describes the reported list and its individual TANs in wire order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "crate::serde::value::Body")]
pub struct Ditaz1 {
    /// Bank-reported state of the list.
    pub status: tan_list::ListStatus,
    /// Numeric identifier assigned by the bank.
    pub list_number: u32,
    /// Date on which the list was issued.
    pub created: Option<jiff::civil::Date>,
    /// Optional sequence of TAN information groups.
    pub records: Vec<tan_list::TanInfo>,
}

// The table names DKTAZ as the reference; the example omits it.
layout!(Ditaz1, "DITAZ", true);

/// Maps one of the bounded numeric fields from HBCI 2.2 IV.6.
macro_rules! bounded_number {
    ($module:ident, $ty:ty, $max:literal) => {
        #[doc = concat!("Checks the HBCI `", stringify!($module), "` limit.")]
        mod $module {
            use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

            /// Applies the permitted range in both codec directions.
            fn check(n: $ty) -> Result<$ty, &'static str> {
                (n <= $max).then_some(n).ok_or(stringify!($module))
            }

            /// Reads a canonical decimal field.
            pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<$ty, D::Error> {
                check(<$ty>::deserialize(d)?).map_err(de::Error::custom)
            }

            /// Emits a checked decimal field.
            pub(super) fn serialize<S: Serializer>(n: &$ty, s: S) -> Result<S::Ok, S::Error> {
                check(*n).map_err(ser::Error::custom)?.serialize(s)
            }
        }
    };
}

bounded_number!(max_jobs, u16, 999);
bounded_number!(min_signatures, u8, 3);

/// Describes BPD for a single job, with no FinTS 3 security-class field.
macro_rules! parameters {
    ($name:ident, $code:literal $(, $flag:ident)?) => {
        #[doc = concat!("Job parameters for `", $code, "`.")]
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub struct $name {
            /// Maximum orders of this type per customer message.
            #[serde(with = "max_jobs")]
            pub max_jobs: u16,
            /// Minimum number of signatures for this order.
            #[serde(with = "min_signatures")]
            pub min_signatures: u8,
            $(/// Whether the customer must identify the list in the order.
            pub $flag: bool,)?
        }
        layout!($name, $code, true);
    };
}

parameters!(Dipaes1, "DIPAES");
parameters!(Ditlas1, "DITLAS");
parameters!(Ditlfs1, "DITLFS", list_number_required);
parameters!(Dipsps1, "DIPSPS");
parameters!(Dipsas1, "DIPSAS");
parameters!(Ditsps1, "DITSPS", list_number_required);
parameters!(Ditazs1, "DITAZS");
