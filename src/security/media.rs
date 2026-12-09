//! Encodes and decodes TAN media inventories and reader information (C.3.1).

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use self::layout::Layout;
use super::{SecurityError, groups, number, read_job, shape, text};
use crate::{
    field::job::JobParameters,
    segments::SegmentPayload,
    wire::{
        ParsedSegment,
        writer::{SegmentWriter, WriteError},
    },
};

mod layout;
pub mod medium;
mod reader;

/// Reports a reader and the customer's explicit procedure confirmation.
#[derive(Debug)]
pub enum Hkhsi1 {
    /// Reports an HHD, optionally identified to the bank.
    Generator {
        /// Identifies the reader to the bank.
        reader_id: Option<Secret<String>>,
        /// Records the customer's explicit procedure confirmation.
        confirmation: Option<bool>,
    },
    /// Reports a Secoder without disclosing its shared secret reader ID.
    Secoder {
        /// Records the customer's explicit procedure confirmation.
        confirmation: Option<bool>,
    },
}

/// Describes the reader identified by the referenced request.
#[derive(Debug, Deserialize, Serialize)]
pub struct Hihsi1 {
    /// Identifies an HHD; must be absent for a Secoder request.
    #[serde(with = "reader::Bounded::<30>")]
    pub reader_id: Option<Secret<String>>,
    /// Names the device manufacturer.
    #[serde(with = "reader::Bounded::<64>")]
    pub manufacturer: Option<Secret<String>>,
    /// Classifies the device.
    #[serde(with = "reader::Bounded::<64>")]
    pub device_class: Option<Secret<String>>,
    /// Names the device model.
    #[serde(with = "reader::Bounded::<64>")]
    pub model: Option<Secret<String>>,
    /// Identifies the firmware version.
    #[serde(with = "reader::Bounded::<64>")]
    pub firmware: Option<Secret<String>>,
}

/// Specifies the bank's reader reporting requirements.
#[derive(Debug)]
pub struct Hihsis1 {
    /// Specifies common order limits.
    pub header: JobParameters,
    /// Requires an ID for an HHD request.
    pub reader_id_required: bool,
    /// Requires the confirmation field in a request.
    pub confirmation_required: bool,
}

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
    fn code(self, version: u16) -> u16 {
        match (self, version <= 2) {
            (Self::All, _) => 0,
            (Self::Active, true) | (Self::Available, false) => 2,
            (Self::Available, true) => 3,
            (Self::Active, false) => 1,
        }
    }

    /// Reads the activation filter using the applicable code table.
    fn read(s: &ParsedSegment, version: u16) -> Result<Self, SecurityError> {
        shape(s, 0, 1, 1)?;
        let code = number(s, 0, 0, 1)?;
        Self::from_code(version, code)
    }

    /// Interprets an activation code using its version's dictionary.
    fn from_code(version: u16, code: u32) -> Result<Self, SecurityError> {
        [Self::All, Self::Active, Self::Available]
            .into_iter()
            .find(|sel| u32::from(sel.code(version)) == code)
            .ok_or(SecurityError::Field("media selection"))
    }
}

/// Checks the direction-specific reference.
fn reference(s: &ParsedSegment, required: bool) -> Result<(), SecurityError> {
    if s.reference().is_some() != required {
        return Err(SecurityError::Field("segment reference"));
    }
    Ok(())
}

/// Returns the permitted inventory filters for this segment version.
fn classes(version: u16) -> &'static str {
    if version == 5 { "ALGMSB" } else { "ALGMS" }
}

/// Reads the class filter introduced in version four.
fn read_class(s: &ParsedSegment, version: u16) -> Result<char, SecurityError> {
    shape(s, 1, 1, 1)?;
    text(s, 1, 0, 1)?
        .chars()
        .next()
        .filter(|c| classes(version).contains(*c))
        .ok_or(SecurityError::Field("media class"))
}

/// Reads the bank's parallel-use policy and inventory in wire order.
fn read_inventory(
    s: &ParsedSegment,
    version: u16,
) -> Result<(u16, Vec<medium::Medium>), SecurityError> {
    groups(s, 1, 100)?;
    shape(s, 0, 1, 1)?;
    let usage = number(s, 0, 0, 1)?;
    if usage > 2 {
        return Err(SecurityError::Field("media usage"));
    }
    let entries = (1..100)
        .take_while(|&g| s.deg(g).is_some())
        .map(|g| medium::decode(s, g, version))
        .collect::<Result<_, _>>()?;
    Ok((usage as u16, entries))
}

/// Writes the inventory after checking version-specific field constraints.
fn write_inventory(
    s: &mut SegmentWriter,
    version: u16,
    usage: u16,
    entries: &[medium::Medium],
) -> Result<(), WriteError> {
    if usage > 2 || entries.len() > 99 {
        return Err(WriteError::InvalidField("media inventory"));
    }
    for entry in entries {
        entry.validate(version)?;
    }
    s.deg().de(usage);
    for entry in entries {
        entry.write(version, &mut s.deg())?;
    }
    Ok(())
}

/// Bridges variable-length media layouts to the positional Serde data model.
macro_rules! layout_serde {
    ($payload:ty) => {
        impl Serialize for $payload {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.to_body()
                    .map_err(ser::Error::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $payload {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::from_body(Deserialize::deserialize(deserializer)?).map_err(de::Error::custom)
            }
        }
    };
}

layout_serde!(Hihsis1);

/// Defines the fixed layouts for the inventory request, reply and parameters.
macro_rules! inventory {
    ($request:ident, $reply:ident, $params:ident, $version:literal $(, $class:ident)?) => {
        /// Selects TAN media by activation state.
        pub struct $request {
            /// Activation state filter.
            pub selection: Selection,
            $(/// Medium class filter, including `A` for all classes.
            pub $class: char,)?
        }
        impl Serialize for $request {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let selection = self.selection.code($version);
                $(let $class = layout::class($version, self.$class).map_err(ser::Error::custom)?;)?
                (selection, $($class,)?).serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $request {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let (selection, $($class,)?) = Deserialize::deserialize(deserializer)?;
                Ok(Self {
                    selection: Selection::from_code($version, selection).map_err(de::Error::custom)?,
                    $($class: layout::class($version, $class).map_err(de::Error::custom)?,)?
                })
            }
        }
        impl SegmentPayload for $request {
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HKTAB";
            const VERSION: u16 = $version;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                reference(s, false)?;
                let count = if Self::VERSION >= 4 { 2 } else { 1 };
                groups(s, count, count)?;
                Ok(Self {
                    selection: Selection::read(s, Self::VERSION)?,
                    $($class: read_class(s, Self::VERSION)?,)?
                })
            }

            fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
                $(if !classes(Self::VERSION).contains(self.$class) {
                    return Err(WriteError::InvalidField("media class"));
                })?
                s.deg().de(self.selection.code(Self::VERSION));
                $(s.deg().de([self.$class as u8].as_slice());)?
                Ok(())
            }
        }
        /// Reports the parallel-use policy and matching media.
        pub struct $reply {
            /// Parallel-use code from the TAN-Einsatzoption dictionary entry.
            pub usage: u16,
            /// Zero to 99 media in wire order.
            pub entries: Vec<medium::Medium>,
        }
        impl Layout for $reply {
            fn to_body(&self) -> Result<crate::serde::value::Body, SecurityError> {
                layout::inventory_body($version, self.usage, &self.entries)
            }

            fn from_body(body: crate::serde::value::Body) -> Result<Self, SecurityError> {
                let (usage, entries) = layout::inventory_entries($version, body)?;
                Ok(Self { usage, entries })
            }
        }
        layout_serde!($reply);
        impl SegmentPayload for $reply {
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HITAB";
            const VERSION: u16 = $version;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                reference(s, true)?;
                let (usage, entries) = read_inventory(s, Self::VERSION)?;
                Ok(Self { usage, entries })
            }

            fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
                write_inventory(s, Self::VERSION, self.usage, &self.entries)
            }
        }
        /// Advertises limits for inventory requests.
        #[derive(Deserialize, Serialize)]
        #[serde(transparent)]
        pub struct $params {
            /// Common business parameter fields.
            pub header: JobParameters,
        }
        impl SegmentPayload for $params {
            type DecodeError = SecurityError;
            const TYPE: &'static str = "HITABS";
            const VERSION: u16 = $version;

            fn decode_body(s: &ParsedSegment) -> Result<Self, Self::DecodeError> {
                reference(s, true)?;
                groups(s, 3, 3)?;
                Ok(Self { header: read_job(s)? })
            }

            fn write(&self, s: &mut SegmentWriter) -> Result<(), WriteError> {
                self.header.write(s);
                Ok(())
            }
        }
    };
}

inventory!(Hktab1, Hitab1, Hitabs1, 1);
inventory!(Hktab2, Hitab2, Hitabs2, 2);
inventory!(Hktab3, Hitab3, Hitabs3, 3);
inventory!(Hktab4, Hitab4, Hitabs4, 4, class);
inventory!(Hktab5, Hitab5, Hitabs5, 5, class);
