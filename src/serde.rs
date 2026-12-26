//! Serde encoding and decoding of FinTS segment bodies.
//!
//! A struct field at the top level describes a data element group. Fields
//! within a group occupy consecutive element positions. Segment headers and
//! message numbering belong to the caller.

use std::fmt;

use crate::wire::writer::WriteError;

pub mod de;
pub mod ser;
pub mod value;

/// Describes a failure to represent or read a payload without exposing its data.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    /// A codec requirement was violated. The description never includes field values.
    #[error("{0}")]
    Invalid(&'static str),
    /// A Serde implementation rejected the data.
    #[error("invalid FinTS payload")]
    Custom,
}

impl Error {
    /// Retains only static diagnostics from shared read/write validators.
    pub(crate) fn validation(error: impl Into<WriteError>) -> Self {
        match error.into() {
            WriteError::InvalidField(field) => Self::Invalid(field),
            WriteError::InvalidCharacter => Self::Invalid("invalid FinTS character"),
            WriteError::Payload(error) => error,
            WriteError::InvalidHeader | WriteError::MessageTooLarge => Self::Custom,
        }
    }
}

impl ::serde::ser::Error for Error {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self::Custom
    }
}

impl ::serde::de::Error for Error {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self::Custom
    }
}
