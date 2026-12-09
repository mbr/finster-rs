//! Positional Serde schemas for the signature request and acknowledgement.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};
use sec::Secret;

use super::{Hiazs1, Hkazs1, Profile, SIGNATURE_LIMIT, Signature};
use crate::wire::writer::WireText;

/// Borrowed signature bytes checked before use in either direction.
#[derive(Deserialize)]
#[serde(transparent)]
struct Blob<'a>(#[serde(borrow)] &'a [u8]);

impl Blob<'_> {
    /// Rejects empty and oversized signature material.
    fn checked(&self) -> Result<&[u8], &'static str> {
        (1..=SIGNATURE_LIMIT)
            .contains(&self.0.len())
            .then_some(self.0)
            .ok_or("signature length")
    }
}

impl Serialize for Blob<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(self.checked().map_err(S::Error::custom)?)
    }
}

impl Serialize for Hkazs1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (_, version) = self.profile.fields().map_err(S::Error::custom)?;
        let method = match self.profile {
            Profile::Rdh(_) => "RDH",
            Profile::Rah(_) => "RAH",
        };
        let control = self.control_reference.reveal();
        WireText::an_required(control, 14, "control reference").map_err(S::Error::custom)?;
        if let Some(token) = &self.continuation {
            WireText::an_required(token.reveal(), 35, "continuation").map_err(S::Error::custom)?;
        }
        let (process, proof, order) = match &self.signature {
            Signature::Native(order) => (7u8, None, order),
            Signature::Visualized {
                confirmation,
                order,
            } => (6, Some(Blob(confirmation.reveal())), order),
        };
        let empty = None::<()>;
        (
            process,
            (method, version),
            &self.control_reference,
            empty,
            proof,
            Blob(order.reveal()),
            empty,
            empty,
            empty,
            empty,
            &self.continuation,
        )
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Hkazs1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        type Empty = Option<()>;
        type Fields<'a> = (
            u8,
            (String, u16),
            Secret<String>,
            Empty,
            Option<Blob<'a>>,
            Blob<'a>,
            Empty,
            Empty,
            Empty,
            Empty,
            Option<Secret<String>>,
        );
        let (
            process,
            (method, version),
            control_reference,
            a,
            proof,
            order,
            b,
            c,
            d,
            e,
            continuation,
        ) = Fields::deserialize(deserializer)?;
        if [a, b, c, d, e].iter().any(Option::is_some)
            || control_reference.reveal().chars().count() > 14
            || continuation
                .as_ref()
                .is_some_and(|s| s.reveal().chars().count() > 35)
        {
            return Err(D::Error::custom("invalid signature fields"));
        }
        let profile = match method.as_str() {
            "RDH" => Profile::Rdh(version),
            "RAH" => Profile::Rah(version),
            _ => return Err(D::Error::custom("security profile")),
        };
        profile.fields().map_err(D::Error::custom)?;
        let order = Secret::new(order.checked().map_err(D::Error::custom)?.to_vec());
        let signature = match (process, proof) {
            (7, None) => Signature::Native(order),
            (6, Some(blob)) => Signature::Visualized {
                confirmation: Secret::new(blob.checked().map_err(D::Error::custom)?.to_vec()),
                order,
            },
            _ => return Err(D::Error::custom("signature process")),
        };
        Ok(Self {
            profile,
            control_reference,
            signature,
            continuation,
        })
    }
}

impl Serialize for Hiazs1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(7)
    }
}

impl<'de> Deserialize<'de> for Hiazs1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        type Empty = Option<()>;
        match <(u8, Empty, Empty, Empty, Empty, Empty)>::deserialize(deserializer)? {
            (7, None, None, None, None, None) => Ok(Self),
            _ => Err(D::Error::custom("signature acknowledgement")),
        }
    }
}
