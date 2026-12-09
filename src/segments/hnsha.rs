//! Credentials carried by a PIN/TAN user signature.

use sec::Secret;

use crate::wire::writer::{DegWriter, WireText, WriteDeg, WriteError};

/// User-provided authentication data (PIN and optional TAN).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserSignature {
    /// Personal identification number.
    pub pin: Secret<String>,
    /// Transaction authentication number, if required.
    pub tan: Option<Secret<String>>,
}

impl UserSignature {
    /// Creates a signature for a message that does not carry a TAN.
    pub fn pin_only<T: Into<String>>(pin: T) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: None,
        }
    }

    /// Creates a signature with both PIN and TAN when the order requires it.
    pub fn with_tan<T: Into<String>, U: Into<String>>(pin: T, tan: U) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: Some(Secret::new(tan.into())),
        }
    }
}

impl WriteDeg for UserSignature {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        deg.de(WireText::an_required(self.pin.reveal(), 99, "PIN")?);
        if let Some(tan) = &self.tan {
            deg.de(WireText::an_required(tan.reveal(), 99, "TAN")?);
        }
        Ok(())
    }
}
