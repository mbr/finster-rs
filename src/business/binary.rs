//! Binary statement responses from FinTS 3.0 Messages, C.2.1.1.1, .2 and .5.
//!
//! These codecs check the FinTS layout, not the embedded SWIFT documents.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, ser::Error as _};

use crate::{segments::SegmentPayload, wire::MAX_BINARY_LENGTH};

/// Encodes one bounded, length-framed statement field.
fn serialize_document<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    if bytes.len() > MAX_BINARY_LENGTH {
        return Err(S::Error::custom("statement length"));
    }
    serializer.serialize_bytes(bytes)
}

/// Copies a statement field after checking its binary framing.
fn deserialize_document<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    <&[u8]>::deserialize(deserializer).map(<[u8]>::to_vec)
}

/// Omits absent pending statements without conflating them with empty documents.
fn serialize_pending<S: Serializer>(
    pending: &Option<Vec<u8>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match pending {
        Some(bytes) => serialize_document(bytes, serializer),
        None => serializer.serialize_none(),
    }
}

/// Reads an optional statement field with its original framing.
fn deserialize_pending<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<u8>>, D::Error> {
    Option::<&[u8]>::deserialize(deserializer).map(|pending| pending.map(<[u8]>::to_vec))
}

/// Defines a response carrying booked and optional pending transactions.
macro_rules! statements {
    ($name:ident, $id:literal, $version:literal) => {
        #[doc = concat!("Statement documents for `", $id, ":", stringify!($version), "`.")]
        #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub struct $name {
            /// Booked transactions in MT 940 format.
            #[serde(
                serialize_with = "serialize_document",
                deserialize_with = "deserialize_document"
            )]
            pub booked: Vec<u8>,
            /// Pending transactions in MT 942 format, if supplied.
            #[serde(
                serialize_with = "serialize_pending",
                deserialize_with = "deserialize_pending"
            )]
            pub pending: Option<Vec<u8>>,
        }

        impl SegmentPayload for $name {
            const TYPE: &'static str = $id;
            const VERSION: u16 = $version;
        }
    };
}

statements!(Hikaz6, "HIKAZ", 6);
statements!(Hikaz7, "HIKAZ", 7);
statements!(Hikan6, "HIKAN", 6);
statements!(Hikan7, "HIKAN", 7);

/// Pending transactions only, in MT 942 format.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Hivmk1 {
    /// Bank-supplied statement bytes.
    #[serde(
        serialize_with = "serialize_document",
        deserialize_with = "deserialize_document"
    )]
    pub pending: Vec<u8>,
}

impl SegmentPayload for Hivmk1 {
    const TYPE: &'static str = "HIVMK";
    const VERSION: u16 = 1;
}
