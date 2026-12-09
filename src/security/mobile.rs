//! Encodes and decodes `Security_PINTAN` C.3.4 mobile management segments.

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use self::{
    order::{Action, Class, Connection, Target},
    parameters::Requirements,
};
use crate::{field::job::JobParameters, segments::SegmentPayload, serde::value::Body};

mod connection_codec;
mod fixed;
pub mod order;
pub mod parameters;

/// Defines the two registration orders, which differ only by identifier.
macro_rules! registration {
    ($ty:ident, $id:literal) => {
        /// Registers a new mobile connection.
        #[derive(Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Registration details.
            pub connection: Connection,
        }
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                connection_codec::encode(&self.connection, None)
                    .map_err(S::Error::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (connection, _) =
                    connection_codec::decode(Body::deserialize(deserializer)?, false)
                        .map_err(D::Error::custom)?;
                Ok(Self { connection })
            }
        }
        impl SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 3;
        }
    };
}
registration!(Hkmtr3, "HKMTR");
registration!(Hkmts3, "HKMTS");

/// Defines the two change orders, which insert the existing connection name.
macro_rules! change {
    ($ty:ident, $id:literal) => {
        /// Changes an existing mobile connection.
        #[derive(Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Existing connection name.
            pub old: Secret<String>,
            /// Replacement details.
            pub connection: Connection,
        }
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                connection_codec::encode(&self.connection, Some(&self.old))
                    .map_err(S::Error::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (connection, old) =
                    connection_codec::decode(Body::deserialize(deserializer)?, true)
                        .map_err(D::Error::custom)?;
                Ok(Self {
                    connection,
                    old: old.ok_or_else(|| D::Error::custom("missing old name"))?,
                })
            }
        }
        impl SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = 3;
        }
    };
}
change!(Hkmta3, "HKMTA");
change!(Hkmtb3, "HKMTB");

/// Activates a registered medium.
#[derive(Debug, Eq, PartialEq)]
pub struct Hkmtf3 {
    /// Class of medium to activate.
    pub class: Class,
    /// Registered medium name.
    pub name: Secret<String>,
    /// Activation code supplied by the bank.
    pub code: Secret<String>,
}
impl SegmentPayload for Hkmtf3 {
    const TYPE: &'static str = "HKMTF";
    const VERSION: u16 = 3;
}

/// Deactivates or deletes a medium.
#[derive(Debug, Eq, PartialEq)]
pub struct Hktml2 {
    /// Medium affected by the order.
    pub target: Target,
    /// Requested state change.
    pub action: Action,
}
impl SegmentPayload for Hktml2 {
    const TYPE: &'static str = "HKTML";
    const VERSION: u16 = 2;
}

/// Defines parameter layouts with or without the connection requirements group.
macro_rules! parameters {
    ($ty:ident, $id:literal, $ver:literal $(, $requirements:ident)?) => {
        /// Describes the order constraints published by the bank.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $ty {
            /// Common order limits.
            pub header: JobParameters,
            $(/// Connection-specific requirements.
            pub $requirements: Requirements,)?
        }
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let (orders, signatures, class) = self.header.into();
                (orders, signatures, class, $(self.$requirements,)?).serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (orders, signatures, class, $($requirements,)?) = Deserialize::deserialize(deserializer)?;
                let header = JobParameters::new(orders, signatures, class).map_err(D::Error::custom)?;
                Ok(Self { header, $($requirements,)? })
            }
        }
        impl SegmentPayload for $ty {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $ver;
        }
    };
}
parameters!(Himtrs3, "HIMTRS", 3, requirements);
parameters!(Himtas3, "HIMTAS", 3, requirements);
parameters!(Himtfs3, "HIMTFS", 3);
parameters!(Hitmls2, "HITMLS", 2);
