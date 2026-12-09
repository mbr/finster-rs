//! Per-job bank parameters (FinTS Formals D.6).

use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

use crate::wire::{
    ParsedSegment,
    writer::{SegmentWriter, WriteError},
};

/// The advertised security class (Formals F, "Sicherheitsklasse").
///
/// HBCI B.1.6 and the legacy business dictionary differ on which keys and
/// certificate checks classes 2 through 4 require. The wire class alone is
/// not a processing policy. PIN/TAN clients must not interpret it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum SecurityClass {
    /// No security service required; also the PIN/TAN-only filler.
    NoService = 0,
    /// Authentication.
    Authentication = 1,
    /// Advanced electronic signature; authentication under HBCI B.1.6.
    AdvancedSignature = 2,
    /// Non-repudiation with an advanced electronic signature.
    AdvancedNonRepudiation = 3,
    /// Non-repudiation with certificate checking.
    CertifiedNonRepudiation = 4,
}

impl Serialize for SecurityClass {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SecurityClass {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

impl FromStr for SecurityClass {
    type Err = WriteError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "0" => Ok(Self::NoService),
            "1" => Ok(Self::Authentication),
            "2" => Ok(Self::AdvancedSignature),
            "3" => Ok(Self::AdvancedNonRepudiation),
            "4" => Ok(Self::CertifiedNonRepudiation),
            _ => Err(WriteError::InvalidField("security class")),
        }
    }
}

impl SecurityClass {
    /// Returns the single-character wire code.
    pub fn as_str(&self) -> &'static str {
        ["0", "1", "2", "3", "4"][*self as usize]
    }
}

impl fmt::Display for SecurityClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Three separate scalar DEGs preceding the job-specific BPD payload.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    into = "(u16, u8, SecurityClass)",
    try_from = "(u16, u8, SecurityClass)"
)]
pub struct JobParameters {
    /// Maximum segments of this order type per customer message.
    max_orders: u16,
    /// Minimum number of signatures on the order.
    min_signatures: u8,
    /// Advertised security service code.
    pub security_class: SecurityClass,
}

impl From<JobParameters> for (u16, u8, SecurityClass) {
    fn from(job: JobParameters) -> Self {
        (job.max_orders, job.min_signatures, job.security_class)
    }
}

impl TryFrom<(u16, u8, SecurityClass)> for JobParameters {
    type Error = WriteError;

    fn try_from((max, signatures, class): (u16, u8, SecurityClass)) -> Result<Self, Self::Error> {
        Self::new(max, signatures, class)
    }
}

impl JobParameters {
    /// Checks the three-digit order limit and the signature count (`0..=3`).
    pub fn new(
        max_orders: u16,
        min_signatures: u8,
        security_class: SecurityClass,
    ) -> Result<Self, WriteError> {
        if max_orders > 999 || min_signatures > 3 {
            return Err(WriteError::InvalidField("job parameters"));
        }
        Ok(Self {
            max_orders,
            min_signatures,
            security_class,
        })
    }

    /// Returns the advertised maximum, retaining zero as transmitted.
    pub fn max_orders(self) -> u16 {
        self.max_orders
    }

    /// Returns the BPD minimum, not the user-specific UPD requirement.
    pub fn min_signatures(self) -> u8 {
        self.min_signatures
    }

    /// Reads only the leading three scalar groups, leaving the suffix to the job codec.
    pub fn read(s: &ParsedSegment) -> Result<Self, WriteError> {
        let error = WriteError::InvalidField("job parameters");
        let scalar = |i| match s.deg(i).map(|g| g.0.as_slice()) {
            Some([de]) if !s.is_binary(i, 0) => Ok(de.0.as_slice()),
            _ => Err(error),
        };
        let max = scalar(0)?;
        if !(1..=3).contains(&max.len())
            || (max.len() > 1 && max[0] == b'0')
            || !max.iter().all(u8::is_ascii_digit)
        {
            return Err(error);
        }
        let [sig @ b'0'..=b'9'] = scalar(1)? else {
            return Err(error);
        };
        Self::new(
            max.iter().fold(0, |n, b| n * 10 + u16::from(b - b'0')),
            sig - b'0',
            std::str::from_utf8(scalar(2)?)
                .map_err(|_| error)?
                .parse()?,
        )
    }

    /// Returns the values in their mandatory wire order.
    fn numbers(self) -> [u16; 3] {
        [
            self.max_orders,
            u16::from(self.min_signatures),
            self.security_class as u16,
        ]
    }

    /// Writes each field in its own DEG.
    pub fn write(self, s: &mut SegmentWriter<'_>) {
        for n in self.numbers() {
            s.deg().de(n);
        }
    }
}
