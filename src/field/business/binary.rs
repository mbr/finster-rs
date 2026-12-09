//! Binary statement responses from FinTS 3.0 Messages, C.2.1.1.1, .2 and .5.
//!
//! These codecs check the FinTS layout, not the embedded SWIFT documents.

use ::serde::{Deserialize, Deserializer, Serializer, ser::Error as _};

use crate::wire::MAX_BINARY_LENGTH;

/// Encodes one bounded, length-framed statement field.
pub(crate) fn serialize_document<S: Serializer>(
    bytes: &[u8],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if bytes.len() > MAX_BINARY_LENGTH {
        return Err(S::Error::custom("statement length"));
    }
    serializer.serialize_bytes(bytes)
}

/// Copies a statement field after checking its binary framing.
pub(crate) fn deserialize_document<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<u8>, D::Error> {
    <&[u8]>::deserialize(deserializer).map(<[u8]>::to_vec)
}

/// Omits absent pending statements without conflating them with empty documents.
pub(crate) fn serialize_pending<S: Serializer>(
    pending: &Option<Vec<u8>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match pending {
        Some(bytes) => serialize_document(bytes, serializer),
        None => serializer.serialize_none(),
    }
}

/// Reads an optional statement field with its original framing.
pub(crate) fn deserialize_pending<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<u8>>, D::Error> {
    Option::<&[u8]>::deserialize(deserializer).map(|pending| pending.map(<[u8]>::to_vec))
}
