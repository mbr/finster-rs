//! Credentials carried by a PIN/TAN user signature.

use ::serde::{Deserialize, Serialize, Serializer, ser::Error as _};
use sec::Secret;

use crate::{
    serde::{
        Error,
        value::{Element, Group},
    },
    wire::writer::{DegWriter, WireText, WriteDeg, WriteError},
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

impl WriteDeg for UserSignature {
    fn write_deg(&self, deg: &mut DegWriter) -> Result<(), WriteError> {
        deg.de(WireText::an_required(self.pin.reveal(), 99, "PIN")?);
        if let Some(tan) = &self.tan {
            deg.de(WireText::an_required(tan.reveal(), 99, "TAN")?);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use ::serde::{Deserialize, Serialize};

    use super::UserSignature;
    use crate::{
        parse_message,
        security::envelope::{Authentication, Hnsha2},
        segments::SegmentPayload,
        serde::{de::from_body, ser::to_body},
        wire::writer::MessageWriter,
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

    /// Compares the physical credential group with the typed legacy trailer.
    #[test]
    fn credential_group_matches_legacy_codec() {
        for wire in [
            b"HNSHA:7:2+R++p?+x'".as_slice(),
            b"HNSHA:7:2+R++p?+x:t?:\xfc'",
        ] {
            let segments = parse_message(wire).expect("wire fixture");
            let old = segments[0].decode_as::<Hnsha2>().expect("legacy trailer");
            let new = from_body::<Trailer>(&segments[0]).expect("serde trailer");
            assert!(
                matches!(&old.authentication, Authentication::PinTan(pin) if *pin == new.credentials)
            );
            let mut output = Vec::new();
            MessageWriter::new(&mut output)
                .append_segment("HNSHA", 7, 2, |segment| old.write(segment))
                .expect("legacy encode");
            let body = to_body(&new).expect("serde encode");
            assert!(
                output
                    .strip_prefix(b"HNSHA:7:2")
                    .and_then(|b| b.strip_suffix(b"'"))
                    == Some(&body)
            );
        }
        for wire in [
            b"HNSHA:7:2+R++p:'".as_slice(),
            b"HNSHA:7:2+R++ p'",
            b"HNSHA:7:2+R++p:@1@t'",
        ] {
            let segments = parse_message(wire).expect("wire fixture");
            assert!(segments[0].decode_as::<Hnsha2>().is_err());
            assert!(from_body::<Trailer>(&segments[0]).is_err());
        }
    }
}
