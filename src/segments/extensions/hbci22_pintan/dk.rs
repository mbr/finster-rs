//! Customer orders from HBCI 2.2 PIN/TAN VI.6.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
use sec::Secret;

use crate::field::security::legacy_mobile::representation::Field;

/// Maps a present replacement PIN through the six-character secret codec.
mod optional_pin {
    use super::{Deserialize, Deserializer, Field, Secret, Serializer};

    /// Wraps a PIN for checked deserialization as an optional scalar.
    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Pin(#[serde(with = "Field::<6>")] Secret<String>);

    /// Reads the optional replacement PIN.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Secret<String>>, D::Error> {
        Ok(Option::<Pin>::deserialize(d)?.map(|pin| pin.0))
    }

    /// Writes a replacement PIN without logging its contents.
    pub(super) fn serialize<S: Serializer>(
        pin: &Option<Secret<String>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match pin {
            Some(pin) => Field::<6>::serialize(pin, s),
            None => s.serialize_none(),
        }
    }
}

/// Maps the optional eight-digit TAN list number.
mod list_number {
    use super::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

    /// Checks the width of a present list number.
    fn check(n: Option<u32>) -> Result<Option<u32>, &'static str> {
        if n.is_some_and(|n| n > 99_999_999) {
            Err("TAN list number exceeds eight digits")
        } else {
            Ok(n)
        }
    }

    /// Reads a canonical numeric identifier.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
        check(Option::deserialize(d)?).map_err(de::Error::custom)
    }

    /// Writes the identifier, omitting it when absent.
    pub(super) fn serialize<S: Serializer>(n: &Option<u32>, s: S) -> Result<S::Ok, S::Error> {
        check(*n).map_err(ser::Error::custom)?.serialize(s)
    }
}

/// Changes the user's PIN.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Dkpae1 {
    /// Replacement PIN, if supplied.
    #[serde(with = "optional_pin")]
    pub pin: Option<Secret<String>>,
}
layout!(Dkpae1, "DKPAE", false);

/// Activates a new TAN list.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Dktlf1 {
    /// TAN from the new list.
    #[serde(with = "Field::<35>")]
    pub tan: Secret<String>,
    /// Identifier of the list to activate.
    #[serde(with = "list_number")]
    pub list_number: Option<u32>,
}
layout!(Dktlf1, "DKTLF", false);

/// Blocks a TAN list.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Dktsp1 {
    /// Identifier of the list to block.
    #[serde(with = "list_number")]
    pub list_number: Option<u32>,
}
layout!(Dktsp1, "DKTSP", false);

/// Defines orders whose only fields are in the segment header.
macro_rules! empty_order {
    ($name:ident, $code:literal, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub struct $name;
        layout!($name, $code, false);
    };
}

empty_order!(Dktla1, "DKTLA", "Requests a new TAN list.");
empty_order!(Dkpsp1, "DKPSP", "Blocks the user's PIN.");
empty_order!(Dkpsa1, "DKPSA", "Removes a PIN block.");
empty_order!(Dktaz1, "DKTAZ", "Requests TAN list usage information.");
