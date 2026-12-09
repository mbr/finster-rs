//! Serde body codec for versioned TAN registration parameters.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::Error as _};

use super::{Requirements, Version};
use crate::{
    field::job::JobParameters,
    security::pins::job,
    serde::value::{Body, Element, Group},
};

/// Encodes the job prefix followed by the version-specific requirements DEG.
pub(in crate::security::pintan) fn serialize<S: Serializer>(
    job: &JobParameters,
    r: &Requirements,
    version: Version,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let cards = !r.card_types.is_empty();
    if (version == Version::V1 && cards)
        || (version != Version::V3 && r.account)
        || r.card_types.len() > 99
        || r.card_types.iter().any(|&code| code > 99)
    {
        return Err(S::Error::custom("invalid TAN registration requirements"));
    }
    let flag = |value| Element::Text(if value { "J" } else { "N" }.into());
    let mut fields = vec![flag(r.list), flag(r.sequence), flag(r.atc_tan)];
    if version != Version::V1 {
        fields.push(flag(cards));
    }
    if version == Version::V3 {
        fields.push(flag(r.account));
    }
    fields.extend(r.card_types.iter().map(|n| Element::Text(n.to_string())));
    let mut groups = Vec::from(job::encode(*job));
    groups.push(Group(fields));
    Body(groups).serialize(serializer)
}

/// Reads a mandatory boolean without accepting binary or omitted elements.
fn flag<E: ::serde::de::Error>(element: &Element) -> Result<bool, E> {
    match element {
        Element::Text(s) if s == "J" => Ok(true),
        Element::Text(s) if s == "N" => Ok(false),
        _ => Err(E::custom("invalid registration flag")),
    }
}

/// Decodes the job prefix and the exact requirements layout for the version.
pub(in crate::security::pintan) fn deserialize<'de, D: Deserializer<'de>>(
    version: Version,
    deserializer: D,
) -> Result<(JobParameters, Requirements), D::Error> {
    let Body(groups) = Body::deserialize(deserializer)?;
    let [prefix @ .., Group(fields)] = groups.as_slice() else {
        return Err(D::Error::custom("missing registration requirements"));
    };
    let job = job::decode(prefix).map_err(D::Error::custom)?;
    let [list, sequence, atc_tan, tail @ ..] = fields.as_slice() else {
        return Err(D::Error::custom("missing registration flags"));
    };
    let flag = flag::<D::Error>;
    let (cards, account, codes) = match (version, tail) {
        (Version::V1, []) => (false, false, tail),
        (Version::V2, [cards, codes @ ..]) => (flag(cards)?, false, codes),
        (Version::V3, [cards, account, codes @ ..]) => (flag(cards)?, flag(account)?, codes),
        _ => return Err(D::Error::custom("invalid registration layout")),
    };
    if cards == codes.is_empty() || codes.len() > 99 {
        return Err(D::Error::custom("invalid registration card list"));
    }
    let card_types = codes
        .iter()
        .map(|element| match element {
            Element::Text(s) => match s.as_bytes() {
                [ones @ b'0'..=b'9'] => Ok(ones - b'0'),
                [tens @ b'1'..=b'9', ones @ b'0'..=b'9'] => Ok(10 * (tens - b'0') + (ones - b'0')),
                _ => Err(D::Error::custom("invalid registration card type")),
            },
            _ => Err(D::Error::custom("invalid registration card type")),
        })
        .collect::<Result<_, _>>()?;
    Ok((
        job,
        Requirements {
            list: flag(list)?,
            sequence: flag(sequence)?,
            atc_tan: flag(atc_tan)?,
            account,
            card_types,
        },
    ))
}
