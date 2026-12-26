//! Account turnover parameters (HBCI 2.2 VII.2.1.1 and FinTS Messages C.2.1.1).

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

use crate::field::{
    catalog::retention::RetentionDays,
    job::{JobParameters, SecurityClass},
};

/// The turnover-specific group following the version-dependent job fields.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct TurnoverOptions {
    /// Number of days of available history.
    pub retention_days: RetentionDays,
    /// Whether a request may limit the number of entries returned.
    pub permits_entry_limit: bool,
    /// Whether a request may select all accounts.
    pub permits_all_accounts: bool,
}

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
type SettingsBody = (u16, u8, SecurityClass, TurnoverOptions);

impl Serialize for TurnoverParameters {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let body: SettingsBody = (
            self.job.max_orders(),
            self.job.min_signatures(),
            self.job.security_class,
            TurnoverOptions {
                retention_days: RetentionDays(self.retention_days),
                permits_entry_limit: self.permits_entry_limit,
                permits_all_accounts: self.permits_all_accounts,
            },
        );
        body.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for TurnoverParameters {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (max, signatures, class, options) = SettingsBody::deserialize(deserializer)?;
        Ok(Self {
            job: JobParameters::new(max, signatures, class).map_err(D::Error::custom)?,
            retention_days: options.retention_days.0,
            permits_entry_limit: options.permits_entry_limit,
            permits_all_accounts: options.permits_all_accounts,
        })
    }
}
