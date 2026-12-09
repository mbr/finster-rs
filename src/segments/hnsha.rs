//! Credentials carried by a PIN/TAN user signature.

use ::serde::{Deserialize, Serialize, Serializer, ser::Error as _};
use sec::Secret;

use crate::{
    serde::{
        Error,
        value::{Element, Group},
    },
    wire::writer::WireText,
};

/// User-provided authentication data (PIN and optional TAN).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Group")]
pub struct UserSignature {
    /// Personal identification number.
    pub pin: Secret<String>,
    /// Transaction authentication number, if required.
    pub tan: Option<Secret<String>>,
}

impl UserSignature {
    /// Creates a signature for a message that does not carry a TAN.
    pub fn pin_only<T: Into<String>>(pin: T) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: None,
        }
    }

    /// Creates a signature with both PIN and TAN when the order requires it.
    pub fn with_tan<T: Into<String>, U: Into<String>>(pin: T, tan: U) -> Self {
        Self {
            pin: Secret::new(pin.into()),
            tan: Some(Secret::new(tan.into())),
        }
    }
}

/// Validates the length and repertoire of one credential without exposing it.
fn credential(text: &str) -> Result<&str, Error> {
    WireText::an_required(text, 99, "credential")
        .map_err(|_| Error::Invalid("invalid credential"))?;
    Ok(text.trim_matches(' '))
}

impl TryFrom<&UserSignature> for Group {
    type Error = Error;

    fn try_from(value: &UserSignature) -> Result<Self, Error> {
        let mut elements = vec![Element::Text(credential(value.pin.reveal())?.to_owned())];
        if let Some(tan) = &value.tan {
            elements.push(Element::Text(credential(tan.reveal())?.to_owned()));
        }
        Ok(Self(elements))
    }
}

impl TryFrom<Group> for UserSignature {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let parse = |element| match element {
            Element::Text(text) if credential(&text)? == text => Ok(Secret::new(text)),
            _ => Err(Error::Invalid("invalid credential")),
        };
        let mut elements = group.0.into_iter();
        let pin = parse(elements.next().ok_or(Error::Invalid("missing PIN"))?)?;
        let tan = elements.next().map(parse).transpose()?;
        if elements.next().is_some() {
            return Err(Error::Invalid("unexpected signature element"));
        }
        Ok(Self { pin, tan })
    }
}

impl Serialize for UserSignature {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Group::try_from(self)
            .map_err(S::Error::custom)?
            .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use ::serde::{Deserialize, Serialize};

    use super::UserSignature;
    use crate::{
        parse_message,
        serde::{de::from_body, ser::to_body},
    };

    /// Positional view of an inline PIN/TAN trailer.
    #[derive(Deserialize, Serialize)]
    struct Trailer {
        /// Signature control reference.
        reference: String,
        /// Unused signature bytes position.
        signature: Option<String>,
        /// Inline authentication group.
        credentials: UserSignature,
    }

    /// Checks escaped credentials, optional TAN placement and binary rejection.
    #[test]
    fn credential_group_preserves_framing() {
        for (wire, expected) in [
            (
                b"HNSHA:7:2+R++p?+x'".as_slice(),
                UserSignature::pin_only("p+x"),
            ),
            (
                b"HNSHA:7:2+R++p?+x:t?:\xfc'",
                UserSignature::with_tan("p+x", "t:\u{fc}"),
            ),
        ] {
            let segments = parse_message(wire).expect("wire fixture");
            let trailer = from_body::<Trailer>(&segments[0]).expect("inline credentials");
            assert_eq!(trailer.credentials, expected);
            let body = to_body(&trailer).expect("encode credentials");
            assert!(body == wire[b"HNSHA:7:2".len()..wire.len() - 1]);
        }
        for wire in [
            b"HNSHA:7:2+R++p:'".as_slice(),
            b"HNSHA:7:2+R++ p'",
            b"HNSHA:7:2+R++p:@1@t'",
        ] {
            let segments = parse_message(wire).expect("wire fixture");
            assert!(from_body::<Trailer>(&segments[0]).is_err());
        }
    }
}
