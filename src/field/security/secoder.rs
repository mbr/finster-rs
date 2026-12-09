//! Secoder wire segments. These codecs do not sign, verify or display orders.

mod parameters;
mod signature;

use sec::Secret;

use super::SecurityError;
use crate::segments::hi::Hihsis1;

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
