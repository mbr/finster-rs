//! Account turnover retrieval parameters (FinTS 3.0 Messages, C.2.1.1).

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use crate::{
    field::job::{JobParameters, SecurityClass},
    segments::SegmentPayload,
};

/// Describes the bank's limits and supported request options for account turnover.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TurnoverParameters {
    /// Per-job bank parameters.
    pub job: JobParameters,
    /// Number of days for which the bank retains turnover data.
    pub retention_days: u16,
    /// Whether a request may limit the number of entries returned.
    pub permits_entry_limit: bool,
    /// Whether a request may select all accounts.
    pub permits_all_accounts: bool,
}

/// Three scalar job groups followed by the turnover-specific group.
type SettingsBody = (u16, u8, SecurityClass, (u16, bool, bool));

impl Serialize for TurnoverParameters {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !(1..=9999).contains(&self.retention_days) {
            return Err(S::Error::custom("invalid turnover retention days"));
        }
        let body: SettingsBody = (
            self.job.max_orders(),
            self.job.min_signatures(),
            self.job.security_class,
            (
                self.retention_days,
                self.permits_entry_limit,
                self.permits_all_accounts,
            ),
        );
        body.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for TurnoverParameters {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (max, signatures, class, (retention_days, permits_entry_limit, permits_all_accounts)) =
            SettingsBody::deserialize(deserializer)?;
        if !(1..=9999).contains(&retention_days) {
            return Err(D::Error::custom("invalid turnover retention days"));
        }
        Ok(Self {
            job: JobParameters::new(max, signatures, class).map_err(D::Error::custom)?,
            retention_days,
            permits_entry_limit,
            permits_all_accounts,
        })
    }
}

/// Defines a versioned turnover parameter segment.
macro_rules! layout {
    ($name:ident, $code:literal, $version:literal) => {
        #[doc = concat!("`", $code, "` segment, version ", $version, ".")]
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
        #[serde(transparent)]
        pub struct $name(#[doc = "Advertised turnover parameters."] pub TurnoverParameters);

        impl SegmentPayload for $name {
            const TYPE: &'static str = $code;
            const VERSION: u16 = $version;
        }
    };
}

layout!(Hikazs6, "HIKAZS", 6);
layout!(Hikazs7, "HIKAZS", 7);
layout!(Hikans6, "HIKANS", 6);
layout!(Hikans7, "HIKANS", 7);
