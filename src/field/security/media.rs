//! Encodes and decodes TAN media inventories and reader information (C.3.1).

use super::SecurityError;

pub(crate) mod layout;
pub mod medium;
pub(crate) mod reader;

/// Selection by activation state, independent of the wire version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection {
    /// All media.
    All,
    /// Currently active media.
    Active,
    /// Media available for activation.
    Available,
}

impl Selection {
    /// Returns the code from the applicable element version.
    pub(crate) fn code(self, version: u16) -> u16 {
        match (self, version <= 2) {
            (Self::All, _) => 0,
            (Self::Active, true) | (Self::Available, false) => 2,
            (Self::Available, true) => 3,
            (Self::Active, false) => 1,
        }
    }

    /// Interprets an activation code using its version's dictionary.
    pub(crate) fn from_code(version: u16, code: u32) -> Result<Self, SecurityError> {
        [Self::All, Self::Active, Self::Available]
            .into_iter()
            .find(|sel| u32::from(sel.code(version)) == code)
            .ok_or(SecurityError::Field("media selection"))
    }
}

/// Returns the permitted inventory filters for this segment version.
fn classes(version: u16) -> &'static str {
    if version == 5 { "ALGMSB" } else { "ALGMS" }
}
