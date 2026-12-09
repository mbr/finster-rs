//! Positional Serde adapters for the security envelope layouts.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, ser::Error as _};
use sec::Secret;

use super::Authentication;
use crate::{
    field::signature::UserSignature,
    segments::{
        hn::{Hnsha2, Hnshk4, Hnvsk3},
        shared::control_reference,
    },
    serde::{
        Error,
        value::{Body, Element, Group},
    },
    wire::writer::WireText,
};

/// Validates an outbound alphanumeric value and removes padding.
pub(super) fn text(value: &str, max: usize) -> Result<Element, Error> {
    WireText::an_required(value, max, "security text")
        .map_err(|_| Error::Invalid("invalid security text"))?;
    Ok(Element::Text(value.trim_matches(' ').to_owned()))
}

/// Checks the inbound text framing, repertoire, length and padding.
pub(super) fn string(element: &Element, max: usize) -> Result<&str, Error> {
    if let Element::Text(s) = element
        && s.trim_matches(' ') == s
        && WireText::an_required(s, max, "security text").is_ok()
    {
        Ok(s)
    } else {
        Err(Error::Invalid("invalid security text"))
    }
}

/// Frames a nonempty outbound binary value.
pub(super) fn bytes(value: &[u8], max: usize) -> Result<Element, Error> {
    if !(1..=max).contains(&value.len()) {
        return Err(Error::Invalid("invalid binary length"));
    }
    Ok(Element::Binary(value.to_owned()))
}

/// Checks the inbound binary framing and length.
pub(super) fn binary(element: &Element, max: usize) -> Result<&[u8], Error> {
    if let Element::Binary(b) = element
        && (1..=max).contains(&b.len())
    {
        Ok(b)
    } else {
        Err(Error::Invalid("invalid binary value"))
    }
}

/// Reads canonical unsigned decimal text with bounded wire width.
pub(super) fn number(element: &Element, width: usize) -> Result<u32, Error> {
    let digits = string(element, width)?;
    if !digits.bytes().all(|c| c.is_ascii_digit()) || (digits.starts_with('0') && digits.len() > 1)
    {
        return Err(Error::Invalid("invalid security number"));
    }
    digits
        .parse()
        .map_err(|_| Error::Invalid("invalid security number"))
}

/// Formats an outbound decimal element.
pub(super) fn num(value: impl ToString) -> Element {
    Element::Text(value.to_string())
}

/// Delegates the runtime envelope layout to its structural conversions.
macro_rules! structural_body {
    ($($ty:ty),+) => {$(
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                Body::try_from(self).map_err(S::Error::custom)?.serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Body::deserialize(deserializer)?.try_into().map_err(::serde::de::Error::custom)
            }
        }
    )+};
}

structural_body!(Hnsha2, Hnshk4, Hnvsk3);

impl TryFrom<&Hnsha2> for Body {
    type Error = Error;

    fn try_from(value: &Hnsha2) -> Result<Self, Error> {
        control_reference(&value.control_reference)
            .map_err(|_| Error::Invalid("invalid control reference"))?;
        let mut groups = vec![Group(vec![text(&value.control_reference, 14)?])];
        match &value.authentication {
            Authentication::NoInlineAuthentication => (),
            Authentication::Signature(signature) => {
                groups.push(Group(vec![bytes(signature.reveal(), 512)?]))
            }
            Authentication::PinTan(credentials) => {
                groups.push(Group::default());
                groups.push(credentials.try_into()?);
            }
        }
        Ok(Body(groups))
    }
}

impl TryFrom<Body> for Hnsha2 {
    type Error = Error;

    fn try_from(body: Body) -> Result<Self, Error> {
        let mut groups = body.0.into_iter();
        let Some(reference) = groups.next() else {
            return Err(Error::Invalid("missing control reference"));
        };
        let [reference] = reference.0.as_slice() else {
            return Err(Error::Invalid("invalid control reference"));
        };
        let reference = string(reference, 14)?;
        control_reference(reference).map_err(|_| Error::Invalid("invalid control reference"))?;
        let authentication = match (groups.next(), groups.next(), groups.next()) {
            (None, None, None) => Authentication::NoInlineAuthentication,
            (Some(group), None, None) => {
                let [signature] = group.0.as_slice() else {
                    return Err(Error::Invalid("invalid validation result"));
                };
                Authentication::Signature(Secret::new(binary(signature, 512)?.to_owned()))
            }
            (Some(empty), Some(credentials), None) if empty.0.is_empty() => {
                Authentication::PinTan(UserSignature::try_from(credentials)?)
            }
            _ => return Err(Error::Invalid("invalid authentication layout")),
        };
        Ok(Self {
            control_reference: reference.to_owned(),
            authentication,
        })
    }
}

/// Preserves binary framing and bounds the encrypted container's single field.
pub(crate) mod encrypted_data {
    use std::fmt;

    use ::serde::{
        Deserializer, Serializer,
        de::{Error, Visitor},
        ser::Error as _,
    };
    use sec::Secret;

    use crate::wire::MAX_BINARY_LENGTH;

    /// Writes the opaque message as a single binary element.
    pub(crate) fn serialize<S: Serializer>(
        value: &Secret<Vec<u8>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        if !(1..=MAX_BINARY_LENGTH).contains(&value.reveal().len()) {
            return Err(S::Error::custom("invalid encrypted data length"));
        }
        s.serialize_bytes(value.reveal())
    }

    /// Checks the binary length before copying opaque bytes.
    struct Data;

    impl Visitor<'_> for Data {
        type Value = Secret<Vec<u8>>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a bounded encrypted data field")
        }
        fn visit_bytes<E: Error>(self, value: &[u8]) -> Result<Self::Value, E> {
            if !(1..=MAX_BINARY_LENGTH).contains(&value.len()) {
                return Err(E::custom("invalid encrypted data length"));
            }
            Ok(Secret::new(value.to_owned()))
        }
    }

    /// Requires binary notation even when the bytes look like text.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Secret<Vec<u8>>, D::Error> {
        d.deserialize_bytes(Data)
    }
}
