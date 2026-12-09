//! Serde field and positional adapters for archived mobile orders.

use sec::Secret;
use serde::{Deserialize, Deserializer, Serializer};

use super::{Account, Action, Hktml1, Options1, Options2, SecurityError, Target, phone_valid};
use crate::{
    field::job::JobParameters,
    security::pins::job,
    serde::value::{Body, Element, Group},
    wire::writer::WireText,
};

/// Requires a group with a single text element.
fn scalar(group: &Group) -> Result<&str, SecurityError> {
    match group.0.as_slice() {
        [Element::Text(s)] => Ok(s),
        _ => Err(SecurityError::Field("mobile scalar")),
    }
}

/// Makes a single-element text group.
fn group(s: &str) -> Group {
    Group(vec![Element::Text(s.into())])
}

/// Checks the common non-normalizing mobile text rules.
fn checked(s: &str, max: usize) -> Result<&str, SecurityError> {
    if s.trim_matches(' ') != s {
        return Err(SecurityError::Field("mobile text"));
    }
    WireText::an_required(s, max, "mobile text")?;
    Ok(s)
}

/// Encodes and decodes a bounded secret field.
pub(super) struct Field<const MAX: usize>;

impl<const MAX: usize> Field<MAX> {
    /// Writes a validated field without normalizing its content.
    pub(super) fn serialize<S: Serializer>(s: &Secret<String>, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(checked(s.reveal(), MAX).map_err(serde::ser::Error::custom)?)
    }
    /// Reads a bounded field using the normal scalar Serde mapping.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        de: D,
    ) -> Result<Secret<String>, D::Error> {
        let s = String::deserialize(de)?;
        checked(&s, MAX).map_err(serde::de::Error::custom)?;
        Ok(Secret::new(s))
    }
    /// Reads the field at a physical group boundary.
    pub(super) fn read(g: &Group) -> Result<Secret<String>, SecurityError> {
        Ok(Secret::new(checked(scalar(g)?, MAX)?.into()))
    }
    /// Builds the corresponding validated physical group.
    pub(super) fn write(s: &Secret<String>) -> Result<Group, SecurityError> {
        Ok(group(checked(s.reveal(), MAX)?))
    }
}

/// Medium identifier field.
pub(super) type Name = Field<32>;
/// National number field.
pub(super) struct Phone;
impl Phone {
    /// Reads the printed phone number including separators.
    pub(super) fn read(g: &Group) -> Result<Secret<String>, SecurityError> {
        let value = Field::<35>::read(g)?;
        if !phone_valid(value.reveal()) {
            return Err(SecurityError::Field("phone"));
        }
        Ok(value)
    }
    /// Emits a checked national number.
    pub(super) fn write(s: &Secret<String>) -> Result<Group, SecurityError> {
        if !phone_valid(s.reveal()) {
            return Err(SecurityError::Field("phone"));
        }
        Field::<35>::write(s)
    }
}
/// Positional number slot in a change order.
pub(super) struct OptionalPhone;
impl OptionalPhone {
    /// Reads a number only from a present group.
    pub(super) fn read(g: &Group) -> Result<Option<Secret<String>>, SecurityError> {
        (!g.0.is_empty()).then(|| Phone::read(g)).transpose()
    }
    /// Preserves the placeholder before the name fields.
    pub(super) fn write(s: &Option<Secret<String>>) -> Result<Group, SecurityError> {
        Ok(s.as_ref()
            .map(Phone::write)
            .transpose()?
            .unwrap_or_default())
    }
}

/// Reads the optional debit account slot.
fn account(g: Option<&Group>) -> Result<Option<Account>, SecurityError> {
    g.filter(|g| !g.0.is_empty())
        .map(Account::from_group)
        .transpose()
}

/// Parses the closed flag domain.
fn flag(s: &str) -> Result<bool, SecurityError> {
    match s {
        "J" => Ok(true),
        "N" => Ok(false),
        _ => Err(SecurityError::Field("boolean")),
    }
}
/// Formats a flag without relying on Rust's boolean spelling.
fn code(v: bool) -> &'static str {
    if v { "J" } else { "N" }
}

impl Options1 {
    /// Parses the version-specific tail.
    pub(super) fn from_groups(g: &[Group]) -> Result<Self, SecurityError> {
        if g.len() > 1 {
            return Err(SecurityError::Field("option count"));
        }
        Ok(Self {
            debit_account: account(g.first())?,
        })
    }
    /// Appends the optional account if present.
    pub(super) fn append(&self, g: &mut Vec<Group>) -> Result<(), SecurityError> {
        if let Some(a) = &self.debit_account {
            g.push(a.to_group()?);
        }
        Ok(())
    }
}
impl Options2 {
    /// Parses the optional account and consent in their declared positions.
    pub(super) fn from_groups(g: &[Group]) -> Result<Self, SecurityError> {
        if g.len() > 2 {
            return Err(SecurityError::Field("option count"));
        }
        Ok(Self {
            debit_account: account(g.first())?,
            consent: g
                .get(1)
                .filter(|g| !g.0.is_empty())
                .map(|g| flag(scalar(g)?))
                .transpose()?,
        })
    }
    /// Appends the tail through its last present group.
    pub(super) fn append(&self, g: &mut Vec<Group>) -> Result<(), SecurityError> {
        let a = self
            .debit_account
            .as_ref()
            .map(Account::to_group)
            .transpose()?;
        if let Some(c) = self.consent {
            g.push(a.unwrap_or_default());
            g.push(group(code(c)));
        } else if let Some(a) = a {
            g.push(a);
        }
        Ok(())
    }
}

/// Serializes a payload through its checked positional representation.
macro_rules! serialize_body {
    ($name:ident, |$this:ident| $body:block) => {
        impl TryFrom<&$name> for Body {
            type Error = SecurityError;
            fn try_from($this: &$name) -> Result<Self, Self::Error> $body
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                Body::try_from(self)
                    .map_err(::serde::ser::Error::custom)?
                    .serialize(serializer)
            }
        }
    };
}
pub(super) use serialize_body;

/// Binds the fixed fields and the version-specific option suffix.
macro_rules! connection {
    ($name:ident,$options:ident,$($field:ident:$adapter:ident),+) => {
        impl TryFrom<Body> for $name {
            type Error = SecurityError;
            fn try_from(body: Body) -> Result<Self, Self::Error> {
                let [$($field,)+ tail @ ..] = body.0.as_slice() else {
                    return Err(SecurityError::Field("connection fields"));
                };
                Ok(Self {
                    $($field: representation::$adapter::read($field)?,)+
                    options: $options::from_groups(tail)?,
                })
            }
        }
        representation::serialize_body!($name, |value| {
            let mut groups = vec![$(representation::$adapter::write(&value.$field)?),+];
            value.options.append(&mut groups)?;
            Ok(Body(groups))
        });
    };
}
pub(super) use connection;

impl TryFrom<Body> for Hktml1 {
    type Error = SecurityError;
    fn try_from(body: Body) -> Result<Self, Self::Error> {
        let [kind, list, mobile, action] = body.0.as_slice() else {
            return Err(SecurityError::Field("removal fields"));
        };
        let target = match (scalar(kind)?, list.0.is_empty(), mobile.0.is_empty()) {
            ("L", false, true) => Target::List(Field::<20>::read(list)?),
            ("M", true, false) => Target::Mobile(Name::read(mobile)?),
            ("G", true, true) => Target::Generator,
            _ => return Err(SecurityError::Field("medium selection")),
        };
        let action = match scalar(action)? {
            "D" => Action::Deactivate,
            "L" => Action::Delete,
            _ => return Err(SecurityError::Field("action")),
        };
        Ok(Self { target, action })
    }
}
serialize_body!(Hktml1, |value| {
    let (kind, list, mobile) = match &value.target {
        Target::List(s) => ("L", Field::<20>::write(s)?, Group::default()),
        Target::Mobile(s) => ("M", Group::default(), Name::write(s)?),
        Target::Generator => ("G", Group::default(), Group::default()),
    };
    Ok(Body(vec![
        group(kind),
        list,
        mobile,
        group(match value.action {
            Action::Deactivate => "D",
            Action::Delete => "L",
        }),
    ]))
});

/// Separates the shared job prefix and the exact fixed-width flag group.
pub(super) fn flags<const N: usize>(
    body: Body,
) -> Result<(JobParameters, [bool; N]), SecurityError> {
    if body.0.len() != 3 + usize::from(N != 0) {
        return Err(SecurityError::Field("parameter groups"));
    }
    let job = job::decode(&body.0[..3])?;
    let mut flags = [false; N];
    if let Some(g) = body.0.get(3) {
        if g.0.len() != N {
            return Err(SecurityError::Field("parameter flags"));
        }
        for (f, e) in flags.iter_mut().zip(&g.0) {
            let Element::Text(s) = e else {
                return Err(SecurityError::Field("boolean"));
            };
            *f = flag(s)?;
        }
    }
    Ok((job, flags))
}
/// Appends a flag group only for layouts declaring one.
pub(super) fn parameters(job: JobParameters, flags: &[bool]) -> Body {
    let mut g = job::encode(job).to_vec();
    if !flags.is_empty() {
        g.push(Group(
            flags
                .iter()
                .map(|&f| Element::Text(code(f).into()))
                .collect(),
        ));
    }
    Body(g)
}
/// Binds named flags to consecutive parameter positions.
macro_rules! parameter_body {
    ($name:ident $(,$i:literal => $field:ident)*) => {
        impl TryFrom<Body> for $name {
            type Error = SecurityError;
            fn try_from(body: Body) -> Result<Self, Self::Error> {
                let (header, [$($field),*]) = representation::flags(body)?;
                Ok(Self { header, $($field),* })
            }
        }
        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                representation::parameters(self.header, &[$(self.$field),*]).serialize(s)
            }
        }
    };
}
pub(super) use parameter_body;
