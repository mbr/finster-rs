//! Structural Serde layouts for key-management requests and replies.

use sec::Secret;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{Certificate, KeyBody, KeyName, Origin, PublicKey, Reply, RevocationTime, require};
use crate::{
    field::security::SecurityError,
    segments::{
        hi::{Hiisa3, Hissp3},
        hk::{Hkisa3, Hksak3, Hkssp3},
    },
    serde::value::{Body, Element, Group},
};

/// Forms an unescaped text element from a validated field.
fn field(value: impl ToString) -> Element {
    Element::Text(value.to_string())
}

/// Forms a group with a single text element.
fn scalar(value: impl ToString) -> Group {
    Group(vec![field(value)])
}

impl KeyBody<'_> {
    /// Maps the sender prefix and operation-dependent suffix into wire positions.
    fn groups(&self, function: u16) -> Result<Body, SecurityError> {
        self.validate()?;
        let mut groups = match self.origin {
            Origin::Customer(profile) => vec![
                scalar(2),
                scalar(function),
                Group(vec![field("RAH"), field(profile)]),
            ],
            Origin::Bank(reply) => vec![
                scalar(1),
                scalar(reply.dialog.reveal().trim_matches(' ')),
                scalar(reply.message),
                scalar(function),
            ],
        };
        let n = self.name;
        groups.push(Group(vec![
            field("280"),
            field(&n.bank),
            field(n.owner.reveal().trim_matches(' ')),
            field(n.kind),
            field(n.number),
            field(n.version),
        ]));
        if let Some(key) = self.key {
            groups.push(Group(vec![
                field(if n.kind == 'V' { 5 } else { 6 }),
                field(key.mode),
                field(10),
                Element::Binary(key.modulus.reveal().clone()),
                field(12),
                Element::Binary(key.exponent.reveal().clone()),
                field(13),
            ]));
        }
        if let Some((reason, effective)) = self.revocation {
            groups.push(scalar(reason));
            if let Some(t) = effective {
                let mut elements = vec![field(6)];
                elements.extend(t.date.map(|date| field(date.strftime("%Y%m%d"))));
                elements.extend(t.time.map(|time| field(time.strftime("%H%M%S"))));
                groups.push(Group(elements));
            } else if self.certificate.is_some() {
                groups.push(Group(Vec::new()));
            }
        }
        if let Some(cert) = self.certificate {
            groups.push(Group(vec![
                field(cert.format),
                Element::Binary(cert.contents.reveal().clone()),
            ]));
        }
        Ok(Body(groups))
    }
}

/// Reports structural errors without exposing element values.
const INVALID: SecurityError = SecurityError::Field("key management fields");

/// Extracts an unpadded text field, leaving repertoire and size to validation.
fn text(element: Element) -> Result<String, SecurityError> {
    match element {
        Element::Text(v) if v.trim_matches(' ') == v => Ok(v),
        _ => Err(INVALID),
    }
}

/// Requires an exact literal including its framing.
fn literal(element: Element, code: &str) -> Result<(), SecurityError> {
    require(text(element)? == code, "key management code")
}

/// Reads an unsigned integer in its canonical spelling.
fn number(element: Element) -> Result<u16, SecurityError> {
    let v = text(element)?;
    require(
        v.bytes().all(|b| b.is_ascii_digit()) && !(v.len() > 1 && v.starts_with('0')),
        "key management number",
    )?;
    v.parse().map_err(|_| INVALID)
}

/// Takes ownership of a binary field without revealing its contents.
fn binary(element: Element) -> Result<Secret<Vec<u8>>, SecurityError> {
    match element {
        Element::Binary(v) => Ok(Secret::new(v)),
        _ => Err(INVALID),
    }
}

/// Consumes key-management groups in schema order.
struct Reader(std::vec::IntoIter<Group>);

impl Reader {
    /// Consumes one group with a fixed number of elements.
    fn group<const N: usize>(&mut self) -> Result<[Element; N], SecurityError> {
        self.0
            .next()
            .ok_or(INVALID)?
            .0
            .try_into()
            .map_err(|_| INVALID)
    }

    /// Reads a one-element numeric group.
    fn num(&mut self) -> Result<u16, SecurityError> {
        let [n] = self.group()?;
        number(n)
    }

    /// Checks the relationship and function and reads the request profile.
    fn profile(&mut self, function: u16) -> Result<u16, SecurityError> {
        require(self.num()? == 2 && self.num()? == function, "key request")?;
        let [rah, version] = self.group()?;
        literal(rah, "RAH")?;
        number(version)
    }

    /// Checks the response prefix and reads its correlation fields.
    fn reply(&mut self, function: u16) -> Result<Reply, SecurityError> {
        require(self.num()? == 1, "key response")?;
        let [dialog] = self.group()?;
        let message = self.num()?;
        require(self.num()? == function, "key response")?;
        Ok(Reply {
            dialog: Secret::new(text(dialog)?),
            message,
        })
    }

    /// Reads a German bank or customer key identifier.
    fn name(&mut self) -> Result<KeyName, SecurityError> {
        let [country, bank, owner, kind, n, version] = self.group()?;
        literal(country, "280")?;
        Ok(KeyName {
            bank: text(bank)?,
            owner: Secret::new(text(owner)?),
            kind: text(kind)?.parse().map_err(|_| INVALID)?,
            number: number(n)?,
            version: number(version)?,
        })
    }

    /// Extracts the typed RSA parameters and verifies their fixed identifiers.
    fn key(&mut self, kind: char) -> Result<PublicKey, SecurityError> {
        let [purpose, mode, algorithm, modulus, m, exponent, e] = self.group()?;
        literal(purpose, if kind == 'V' { "5" } else { "6" })?;
        literal(algorithm, "10")?;
        literal(m, "12")?;
        literal(e, "13")?;
        Ok(PublicKey {
            mode: number(mode)?,
            modulus: binary(modulus)?,
            exponent: binary(exponent)?,
        })
    }

    /// Consumes a group, treating a single omitted field as absent.
    fn optional(&mut self) -> Option<Vec<Element>> {
        self.0
            .next()
            .map(|g| g.0)
            .filter(|v| !matches!(v.as_slice(), [Element::Omitted]))
    }

    /// Reads the optional final certificate, rejecting any extra groups.
    fn certificate(&mut self) -> Result<Option<Certificate>, SecurityError> {
        let elements = self.optional();
        require(self.0.next().is_none(), "key management suffix")?;
        elements
            .map(|v| {
                let [format, contents]: [_; 2] = v.try_into().map_err(|_| INVALID)?;
                Ok(Certificate {
                    format: number(format)?,
                    contents: binary(contents)?,
                })
            })
            .transpose()
    }

    /// Reads a type-only, date-only, or complete revocation timestamp.
    fn effective(&mut self) -> Result<Option<RevocationTime>, SecurityError> {
        let Some(v) = self.optional().filter(|v| !v.is_empty()) else {
            return Ok(None);
        };
        let mut elements = v.into_iter();
        literal(elements.next().ok_or(INVALID)?, "6")?;
        let mut digits = |width| match elements.next() {
            None | Some(Element::Omitted) => Ok(None),
            Some(Element::Text(s)) if s.len() == width && s.bytes().all(|b| b.is_ascii_digit()) => {
                Ok(Some(s))
            }
            _ => Err(INVALID),
        };
        let date = digits(8)?
            .map(|s| format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..]).parse())
            .transpose()
            .map_err(|_| INVALID)?;
        let time = digits(6)?
            .map(|s| {
                require(&s[4..] < "60", "revocation seconds")?;
                format!("{}:{}:{}", &s[..2], &s[2..4], &s[4..])
                    .parse()
                    .map_err(|_| INVALID)
            })
            .transpose()?;
        require(elements.next().is_none(), "revocation timestamp")?;
        Ok(Some(RevocationTime { date, time }))
    }
}

/// Couples each body layout to its fixed function and shared semantic checks.
macro_rules! layout {
    ($ty:ident, $code:literal, |$r:ident| $origin:ident, $name:ident, $($field:ident: $read:expr,)*) => {
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.body()
                    .groups($code)
                    .map_err(serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                fn read($r: &mut Reader) -> Result<$ty, SecurityError> {
                    let $origin = $r.$origin($code)?;
                    let $name = $r.name()?;
                    Ok($ty { $origin, $($field: $read,)* $name, certificate: $r.certificate()? })
                }
                let mut reader = Reader(Body::deserialize(deserializer)?.0.into_iter());
                let value = read(&mut reader).map_err(serde::de::Error::custom)?;
                value.body().validate().map_err(serde::de::Error::custom)?;
                Ok(value)
            }
        }
    };
}

layout!(Hkisa3, 124, |r| profile, name,);
layout!(Hksak3, 112, |r| profile, name, key: r.key(name.kind)?,);
layout!(Hiisa3, 224, |r| reply, name, key: r.key(name.kind)?,);
layout!(Hkssp3, 130, |r| profile, name, reason: r.num()?, effective: r.effective()?,);
layout!(Hissp3, 231, |r| reply, name, reason: r.num()?, effective: r.effective()?.ok_or(INVALID)?,);
