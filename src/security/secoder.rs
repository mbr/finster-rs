//! Secoder wire segments. These codecs do not sign, verify or display orders.

mod parameters;
mod signature;

use ::serde::Deserialize;
use sec::Secret;

use super::{SecurityError, media::Hihsis1};
use crate::{field::job::JobParameters, segments::SegmentPayload, serde::value::Body};

/// Maximum size in bytes of either Secoder signature.
const SIGNATURE_LIMIT: usize = 4 * 1024;

/// Security profile named by a function-811 request (Secoder C.2.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    /// RSA/DES hybrid profile version.
    Rdh(u16),
    /// RSA/AES hybrid profile version.
    Rah(u16),
}

impl Profile {
    /// Returns the profile components permitted by the Secoder specification.
    fn fields(self) -> Result<(&'static str, u16), SecurityError> {
        match self {
            Self::Rdh(v @ (3 | 5..=9)) => Ok(("RDH", v)),
            Self::Rah(v @ (7 | 9)) => Ok(("RAH", v)),
            _ => Err(SecurityError::Field("security profile")),
        }
    }
}

/// Customer signature for a visualized or native order.
#[derive(Debug)]
pub enum Signature {
    /// Process 6: includes proof of visualization.
    Visualized {
        /// Visualization confirmation signature.
        confirmation: Secret<Vec<u8>>,
        /// Signature over the order and visualization data.
        order: Secret<Vec<u8>>,
    },
    /// Process 7: native profile signature without visualization.
    Native(Secret<Vec<u8>>),
}

/// Function-811 customer security data (`HKAZS:1`).
#[derive(Debug)]
pub struct Hkazs1 {
    /// Profile used by the signing key.
    pub profile: Profile,
    /// Identifies the corresponding signature header.
    pub control_reference: Secret<String>,
    /// Signature material supplied by the caller.
    pub signature: Signature,
    /// Optional continuation token.
    pub continuation: Option<Secret<String>>,
}

/// Bank acknowledgement of a native signature (`HIAZS:1`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hiazs1;

/// Alternative security procedures offered for particular orders (`HIAZSS:1`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hiazss1 {
    /// Bank limits for the parameterized transaction.
    pub header: JobParameters,
    /// One compound transaction/version record per DE.
    pub transactions: Vec<String>,
}

/// Display metadata and transaction-specific bindings (`HIVISS:1`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Body")]
pub struct Hiviss1 {
    /// Bank limits for the parameterized transaction.
    pub header: JobParameters,
    /// Ordered display datasets; two datasets may share an index.
    pub display_table: String,
    /// Ordered visualization instructions, one compound DE per transaction.
    pub rules: Vec<String>,
}

/// Checks the Secoder restriction on shared `HIHSIS` reader parameters.
///
/// This check requires knowledge of the selected profile. The shared reader
/// wire codec accepts both settings of the confirmation flag.
pub fn validate_reader(reader: &Hihsis1) -> Result<(), SecurityError> {
    if reader.confirmation_required {
        return Err(SecurityError::Field("Secoder confirmation requirement"));
    }
    Ok(())
}

impl SegmentPayload for Hkazs1 {
    const TYPE: &'static str = "HKAZS";
    const VERSION: u16 = 1;
}

impl SegmentPayload for Hiazs1 {
    const TYPE: &'static str = "HIAZS";
    const VERSION: u16 = 1;
}
