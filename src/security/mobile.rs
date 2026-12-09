//! Encodes and decodes `Security_PINTAN` C.3.4 mobile management segments.

use sec::Secret;

use self::{
    order::{Action, Class, Connection, Target, field, scalar},
    parameters::Requirements,
};
use super::{SecurityError, groups, read_job, text};
use crate::{
    field::job::JobParameters,
    segments::{DecodePayload, SegmentPayload},
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
};

pub mod order;
pub mod parameters;

/// Checks whether a customer reference is required.
fn reference(s: &ParsedSegment, referenced: bool) -> Result<(), SecurityError> {
    if s.reference().is_some() != referenced {
        return Err(SecurityError::Field("segment reference"));
    }
    Ok(())
}

/// Defines the two registration orders, which differ only by identifier.
macro_rules! registration {
    ($ty:ident, $id:literal) => {
        /// Registers a new mobile connection.
        #[derive(Debug)]
        pub struct $ty {
            /// Registration details.
            pub connection: Connection,
        }
        impl DecodePayload for $ty {
            type Error = SecurityError;
            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
                reference(s, false)?;
                Ok(Self {
                    connection: Connection::decode(s, 2)?,
                })
            }
        }
        impl SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 3;
            fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                self.connection.write(s, None)
            }
        }
    };
}
registration!(Hkmtr3, "HKMTR");
registration!(Hkmts3, "HKMTS");

/// Defines the two change orders, which insert the existing connection name.
macro_rules! change {
    ($ty:ident, $id:literal) => {
        /// Changes an existing mobile connection.
        #[derive(Debug)]
        pub struct $ty {
            /// Existing connection name.
            pub old: Secret<String>,
            /// Replacement details.
            pub connection: Connection,
        }
        impl DecodePayload for $ty {
            type Error = SecurityError;
            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
                reference(s, false)?;
                Ok(Self {
                    old: Secret::new(scalar(s, 2, 32)?),
                    connection: Connection::decode(s, 3)?,
                })
            }
        }
        impl SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 3;
            fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                self.connection.write(s, Some(&self.old))
            }
        }
    };
}
change!(Hkmta3, "HKMTA");
change!(Hkmtb3, "HKMTB");

/// Activates a registered medium.
#[derive(Debug)]
pub struct Hkmtf3 {
    /// Class of medium to activate.
    pub class: Class,
    /// Registered medium name.
    pub name: Secret<String>,
    /// Activation code supplied by the bank.
    pub code: Secret<String>,
}
impl DecodePayload for Hkmtf3 {
    type Error = SecurityError;
    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, false)?;
        groups(s, 3, 3)?;
        Ok(Self {
            class: Class::decode(s)?,
            name: Secret::new(scalar(s, 1, 32)?),
            code: Secret::new(scalar(s, 2, 64)?),
        })
    }
}
impl SegmentPayload for Hkmtf3 {
    const TYPE: &'static str = "HKMTF";
    const VERSION: u16 = 3;
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        s.deg().de(self.class.code());
        field(s, Some(&self.name), 32)?;
        field(s, Some(&self.code), 64)
    }
}

/// Deactivates or deletes a medium.
#[derive(Debug)]
pub struct Hktml2 {
    /// Medium affected by the order.
    pub target: Target,
    /// Requested state change.
    pub action: Action,
}
impl DecodePayload for Hktml2 {
    type Error = SecurityError;
    fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
        reference(s, false)?;
        groups(s, 4, 4)?;
        Ok(Self {
            target: Target::decode(s)?,
            action: match scalar(s, 3, 1)?.as_str() {
                "D" => Action::Deactivate,
                "L" => Action::Delete,
                _ => return Err(SecurityError::Field("medium action")),
            },
        })
    }
}
impl SegmentPayload for Hktml2 {
    const TYPE: &'static str = "HKTML";
    const VERSION: u16 = 2;
    fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
        self.target.write(s)?;
        s.deg().de(match self.action {
            Action::Deactivate => b"D".as_slice(),
            Action::Delete => b"L".as_slice(),
        });
        Ok(())
    }
}

/// Defines parameter layouts with or without the connection requirements group.
macro_rules! parameters {
    ($ty:ident, $id:literal, $ver:literal, $count:literal $(, $requirements:ident)?) => {
        /// Describes the order constraints published by the bank.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Common order limits.
            pub header: JobParameters,
            $(/// Connection-specific requirements.
            pub $requirements: Requirements,)?
        }
        impl DecodePayload for $ty {
            type Error = SecurityError;
            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::Error> {
                reference(s, true)?;
                groups(s, $count, $count)?;
                Ok(Self { header: read_job(s)?, $($requirements: Requirements::decode(s)?,)? })
            }
        }
        impl SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
            fn write(&self, s: &mut SegmentWriter<'_>) -> Result<(), WriteError> {
                self.header.write(s);
                $(self.$requirements.write(s);)?
                Ok(())
            }
        }
    };
}
parameters!(Himtrs3, "HIMTRS", 3, 4, requirements);
parameters!(Himtas3, "HIMTAS", 3, 4, requirements);
parameters!(Himtfs3, "HIMTFS", 3, 3);
parameters!(Hitmls2, "HITMLS", 2, 3);

/// Converts a FinTS boolean to its wire value.
fn yes_no(b: bool) -> &'static [u8] {
    if b { b"J" } else { b"N" }
}

/// Reads a required FinTS boolean.
fn flag(s: &ParsedSegment, g: usize, d: usize) -> Result<bool, SecurityError> {
    match text(s, g, d, 1)?.as_str() {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("boolean")),
    }
}
