//! Serde body mappings for method advertisements.

use ::serde::{Serialize, Serializer, ser::Error};

use super::{CompressionMethod, Hikpv1, Hishv3, SecurityMethod, Supported, number};
use crate::{
    segments::SerdeSegmentPayload,
    serde::{
        Error as BodyError,
        de::from_body,
        value::{Body, Element, Group},
    },
    wire::{ParsedSegment, writer::WriteError},
};

/// Maps each method and its repeated versions to one group.
fn groups<M>(offers: &[Supported<M>], code: impl Fn(&M) -> String) -> impl Iterator<Item = Group> {
    offers.iter().map(move |offer| {
        Group(
            std::iter::once(Element::Text(code(&offer.method)))
                .chain(offer.versions.iter().map(|v| Element::Text(v.to_string())))
                .collect(),
        )
    })
}

/// Requires an unframed scalar for a method code or version.
fn text(element: &Element) -> Result<&str, WriteError> {
    match element {
        Element::Text(value) => Ok(value),
        _ => Err(WriteError::InvalidField("method field")),
    }
}

/// Reads ordered offers with a method-specific code dictionary.
fn methods<M>(
    groups: &[Group],
    decode: fn(&[u8]) -> Result<M, WriteError>,
) -> Result<Vec<Supported<M>>, WriteError> {
    if !(1..=9).contains(&groups.len()) {
        return Err(WriteError::InvalidField("method count"));
    }
    groups
        .iter()
        .map(|Group(fields)| {
            let Some((code, versions)) = fields.split_first() else {
                return Err(WriteError::InvalidField("method group"));
            };
            if !(1..=9).contains(&versions.len()) {
                return Err(WriteError::InvalidField("method versions"));
            }
            Ok(Supported {
                method: decode(text(code)?.as_bytes())?,
                versions: versions
                    .iter()
                    .map(|v| number(text(v)?.as_bytes()))
                    .collect::<Result<_, _>>()?,
            })
        })
        .collect()
}

impl Serialize for Hishv3 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(S::Error::custom)?;
        let mixing = if self.mixing_allowed { "J" } else { "N" };
        Body(
            std::iter::once(Group(vec![Element::Text(mixing.into())]))
                .chain(groups(&self.methods, |m| {
                    String::from_utf8_lossy(m.code()).into_owned()
                }))
                .collect(),
        )
        .serialize(serializer)
    }
}

impl SerdeSegmentPayload for Hishv3 {
    fn decode_serde_body(segment: &ParsedSegment) -> Result<Self, BodyError> {
        let reference = segment
            .reference()
            .ok_or(BodyError::Invalid("missing reference"))?;
        Self::from_groups(from_body(segment)?, reference)
            .map_err(|_| BodyError::Invalid("security offers"))
    }
}

impl Hishv3 {
    /// Binds the decoded advertisement to its customer segment.
    fn from_groups(body: Body, reference: u16) -> Result<Self, WriteError> {
        let Some((Group(flag), offers)) = body.0.split_first() else {
            return Err(WriteError::InvalidField("missing mixing flag"));
        };
        let mixing_allowed = match flag.as_slice() {
            [Element::Text(s)] if s == "J" => true,
            [Element::Text(s)] if s == "N" => false,
            _ => return Err(WriteError::InvalidField("mixing allowed")),
        };
        let response = Self {
            reference,
            mixing_allowed,
            methods: methods(offers, SecurityMethod::decode)?,
        };
        response.validate()?;
        Ok(response)
    }
}

impl Serialize for Hikpv1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(S::Error::custom)?;
        Body(groups(&self.methods, |m| (*m as u16).to_string()).collect()).serialize(serializer)
    }
}

impl SerdeSegmentPayload for Hikpv1 {
    fn decode_serde_body(segment: &ParsedSegment) -> Result<Self, BodyError> {
        let reference = segment
            .reference()
            .ok_or(BodyError::Invalid("missing reference"))?;
        Self::from_groups(from_body(segment)?, reference)
            .map_err(|_| BodyError::Invalid("compression offers"))
    }
}

impl Hikpv1 {
    /// Binds the decoded advertisement to its customer segment.
    fn from_groups(body: Body, reference: u16) -> Result<Self, WriteError> {
        let response = Self {
            reference,
            methods: methods(&body.0, CompressionMethod::decode)?,
        };
        response.validate()?;
        Ok(response)
    }
}
