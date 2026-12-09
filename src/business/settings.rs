//! Account turnover retrieval parameters (FinTS 3.0 Messages, C.2.1.1).

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use crate::{
    business::{Error, reject_binary},
    field::job::{JobParameters, SecurityClass},
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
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

/// Reads the required positive retention period without redundant leading zeroes.
fn days(bytes: &[u8]) -> Result<u16, Error> {
    if !(1..=4).contains(&bytes.len()) || bytes[0] == b'0' || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(Error::Invalid("turnover retention days"));
    }
    Ok(bytes
        .iter()
        .fold(0, |n, digit| n * 10 + u16::from(digit - b'0')))
}

/// Reads a German yes/no field.
fn yes_no(bytes: &[u8]) -> Result<bool, Error> {
    match bytes {
        b"J" => Ok(true),
        b"N" => Ok(false),
        _ => Err(Error::Invalid("turnover yes/no field")),
    }
}

impl TurnoverParameters {
    /// Reads the common parameter fields.
    fn decode(seg: &ParsedSegment) -> Result<Self, Error> {
        reject_binary(seg)?;
        let Some([retention, limit, all]) = seg.deg(3).map(|deg| deg.0.as_slice()) else {
            return Err(Error::Invalid("turnover parameter group"));
        };
        if seg.deg(4).is_some() {
            return Err(Error::Invalid("unexpected turnover field"));
        }
        Ok(Self {
            job: JobParameters::read(seg).map_err(|_| Error::Invalid("job parameters"))?,
            retention_days: days(&retention.0)?,
            permits_entry_limit: yes_no(&limit.0)?,
            permits_all_accounts: yes_no(&all.0)?,
        })
    }

    /// Writes the common parameter fields.
    fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
        if !(1..=9999).contains(&self.retention_days) {
            return Err(WriteError::InvalidField("turnover retention days"));
        }
        let flag = |value| if value { b"J".as_slice() } else { b"N" };
        self.job.write(seg);
        seg.deg()
            .de(self.retention_days)
            .de(flag(self.permits_entry_limit))
            .de(flag(self.permits_all_accounts));
        Ok(())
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
            type DecodeError = Error;

            fn decode_body(seg: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                super::check_reference::<Self>(seg)?;
                TurnoverParameters::decode(seg).map(Self)
            }

            fn write(&self, seg: &mut SegmentWriter) -> Result<(), WriteError> {
                self.0.write(seg)
            }
        }
    };
}

layout!(Hikazs6, "HIKAZS", 6);
layout!(Hikazs7, "HIKAZS", 7);
layout!(Hikans6, "HIKANS", 6);
layout!(Hikans7, "HIKANS", 7);
