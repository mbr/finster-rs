//! Serde body codec for the certificate transmission policy.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{policy::Procedure, require};
use crate::{
    field::security::{SecurityError, pins::job},
    segments::hi::Hicers1,
    serde::value::{Body, Element, Group},
};

/// Encodes a certificate flag as a FinTS yes/no element.
fn flag(value: bool) -> Element {
    Element::Text(if value { "J" } else { "N" }.into())
}

/// Reads a certificate flag, rejecting omissions and binary fields.
fn read_flag(element: &Element) -> Result<bool, SecurityError> {
    match element {
        Element::Text(s) if s == "J" => Ok(true),
        Element::Text(s) if s == "N" => Ok(false),
        _ => Err(SecurityError::Field("certificate flag")),
    }
}

impl Serialize for Hicers1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.procedures.len() > 9 {
            return Err(serde::ser::Error::custom("certificate procedures"));
        }
        let mut policy = vec![
            Element::Text(u8::from(self.priority).to_string()),
            flag(self.processing_required),
        ];
        if let Some(kinds) = self.kinds {
            policy.extend(kinds.map(flag));
        } else if !self.procedures.is_empty() {
            policy.extend([Element::Omitted, Element::Omitted, Element::Omitted]);
        }
        for procedure in &self.procedures {
            match procedure {
                Procedure::Rah => {
                    policy.extend([Element::Text("RAH".into()), Element::Text("7".into())])
                }
                Procedure::Rdh(versions) => {
                    if !(1..=9).contains(&versions.len())
                        || !versions.iter().all(|v| matches!(v, 6 | 7))
                    {
                        return Err(serde::ser::Error::custom("certificate profile versions"));
                    }
                    policy.push(Element::Text("RDH".into()));
                    policy.extend(versions.iter().map(|v| Element::Text(v.to_string())));
                }
            }
        }
        let mut groups = Vec::from(job::encode(self.header));
        groups.push(Group(policy));
        Body(groups).serialize(serializer)
    }
}

/// Decodes the variable-width certificate procedure list.
fn procedures(mut elements: &[Element]) -> Result<Vec<Procedure>, SecurityError> {
    let mut result = Vec::new();
    while !elements.is_empty() {
        require(result.len() < 9, "certificate procedures")?;
        match elements {
            [Element::Text(method), Element::Text(v), rest @ ..] if method == "RAH" && v == "7" => {
                result.push(Procedure::Rah);
                elements = rest;
            }
            [Element::Text(method), rest @ ..] if method == "RDH" => {
                elements = rest;
                let mut versions = Vec::new();
                while let [Element::Text(s), rest @ ..] = elements {
                    let version = match s.as_str() {
                        "6" => 6,
                        "7" => 7,
                        _ => break,
                    };
                    require(versions.len() < 9, "certificate profile versions")?;
                    versions.push(version);
                    elements = rest;
                }
                require(!versions.is_empty(), "certificate profile versions")?;
                result.push(Procedure::Rdh(versions));
            }
            _ => return Err(SecurityError::Field("certificate procedure")),
        }
    }
    Ok(result)
}

impl TryFrom<Body> for Hicers1 {
    type Error = SecurityError;

    fn try_from(body: Body) -> Result<Self, Self::Error> {
        let [prefix @ .., policy] = body.0.as_slice() else {
            return Err(SecurityError::Field("group count"));
        };
        let header = job::decode(prefix)?;
        let fields = policy.0.as_slice();
        require((2..=95).contains(&fields.len()), "element count")?;
        let priority = match &fields[0] {
            Element::Text(s) if s == "0" => false,
            Element::Text(s) if s == "1" => true,
            _ => return Err(SecurityError::Field("certificate priority")),
        };
        let processing_required = read_flag(&fields[1])?;
        let kinds = match &fields[2..fields.len().min(5)] {
            slots if slots.iter().all(|e| matches!(e, Element::Omitted)) => None,
            [d, s, v] => Some([read_flag(d)?, read_flag(s)?, read_flag(v)?]),
            _ => return Err(SecurityError::Field("certificate types")),
        };
        Ok(Self {
            header,
            priority,
            processing_required,
            kinds,
            procedures: procedures(fields.get(5..).unwrap_or_default())?,
        })
    }
}

impl<'de> Deserialize<'de> for Hicers1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Body::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}
