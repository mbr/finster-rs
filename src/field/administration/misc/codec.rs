//! Positional Serde representations for dialog administration.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use super::Access;
use crate::{
    field::{BankId, CountryCode},
    segments::{
        hi::{Hikim2, Hikom4},
        hk::{Hkend1, Hkidn2, Hkkom4, Hkvvb3},
    },
    serde::{
        Error,
        value::{Body, Element, Group},
    },
};

/// Derives positional field traversal and checks domain invariants in both directions.
macro_rules! checked {
    ($payload:ident, $remote:literal, $wire:ident { $($fields:tt)* }) => {
        #[doc = concat!("Positional representation of [`", stringify!($payload), "`].")]
        #[derive(Deserialize, Serialize)]
        #[serde(remote = $remote)]
        struct $wire { $($fields)* }

        impl Serialize for $payload {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.validate().map_err(ser::Error::custom)?;
                $wire::serialize(self, serializer)
            }
        }

        impl<'de> Deserialize<'de> for $payload {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = $wire::deserialize(deserializer)?;
                value.validate().map_err(de::Error::custom)?;
                Ok(value)
            }
        }
    };
}

checked!(
    Hkidn2,
    "Hkidn2",
    Identification {
        bank: BankId,
        customer: String,
        system: String,
        #[serde(with = "status")]
        system_required: bool,
    }
);
checked!(
    Hkvvb3,
    "Hkvvb3",
    Preparation {
        bpd: u16,
        upd: u16,
        language: u16,
        product: String,
        version: String
    }
);
checked!(Hkend1, "Hkend1", End { id: String });
checked!(
    Hikim2,
    "Hikim2",
    Announcement {
        subject: String,
        #[serde(with = "message_text")]
        text: String
    }
);
checked!(Hkkom4, "Hkkom4", Request {
    #[serde(deserialize_with = "optional_bank")] from: Option<BankId>,
    #[serde(deserialize_with = "optional_bank")] to: Option<BankId>,
    limit: Option<u16>,
    continuation: Option<String>,
});

/// Accepts an explicitly empty country/code pair as an omitted bank.
fn optional_bank<'de, D: Deserializer<'de>>(d: D) -> Result<Option<BankId>, D::Error> {
    match <(Option<CountryCode>, Option<String>)>::deserialize(d)? {
        (Some(country), code) => Ok(Some(BankId { country, code })),
        (None, None) => Ok(None),
        _ => Err(de::Error::custom("missing country")),
    }
}

/// Distinguishes numeric system status from a FinTS yes/no field.
mod status {
    use super::{Deserialize, Deserializer, Serializer, de};

    /// Writes the numeric flag.
    pub(super) fn serialize<S: Serializer>(value: &bool, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(u8::from(*value))
    }

    /// Reads only the two defined codes.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
        match u8::deserialize(d)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(de::Error::custom("invalid system status")),
        }
    }
}

/// Preserves padding and line breaks in the announcement body.
mod message_text {
    use super::{Deserialize, Deserializer, Element, Group, Serialize, Serializer, de};

    /// Writes the validated message without `an` normalization.
    pub(super) fn serialize<S: Serializer>(value: &str, s: S) -> Result<S::Ok, S::Error> {
        Group(vec![Element::Text(value.into())]).serialize(s)
    }

    /// Requires a text-framed scalar.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let mut elements = Group::deserialize(d)?.0.into_iter();
        match (elements.next(), elements.next()) {
            (Some(Element::Text(v)), None) => Ok(v),
            _ => Err(de::Error::custom("expected message text")),
        }
    }
}

/// Wraps one text value for a dynamic communication group.
fn element(value: impl ToString) -> Element {
    Element::Text(value.to_string())
}

/// Maps a communication service to its conditional fields.
fn access_group(access: &Access) -> Group {
    Group(match access {
        Access::Https(address) => vec![element(3), element(address)],
        Access::TOnline { address, suffix } => vec![element(1), element(address), element(suffix)],
        Access::Tcp {
            address,
            filter,
            version,
        } => {
            let mut fields = vec![
                element(2),
                element(address),
                Element::Omitted,
                element(filter),
            ];
            fields.extend(version.map(element));
            fields
        }
    })
}

/// Reads an unsigned `num` without signs or redundant leading zeroes.
fn number(s: &str) -> Result<u16, Error> {
    if s.len() > 1 && s.starts_with('0') || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(Error::Invalid("invalid num"));
    }
    s.parse().map_err(|_| Error::Invalid("invalid num"))
}

/// Reads bounded text slots, normalizing shortened and explicitly omitted tails.
fn slots<const N: usize>(group: Group) -> Result<[Option<String>; N], Error> {
    if group.0.len() > N {
        return Err(Error::Invalid("unexpected communication fields"));
    }
    let mut slots = std::array::from_fn(|_| None);
    for (slot, value) in slots.iter_mut().zip(group.0) {
        match value {
            Element::Text(v) => *slot = Some(v),
            Element::Omitted => (),
            Element::Binary(_) => return Err(Error::Invalid("binary in communication details")),
        }
    }
    Ok(slots)
}

/// Interprets conditional slots using the service discriminator.
fn read_access(group: Group) -> Result<Access, Error> {
    let [service, address, suffix, filter, version] = slots(group)?;
    let address = address.ok_or(Error::Invalid("missing address"))?;
    match (service.as_deref(), suffix, filter, version) {
        (Some("1"), Some(suffix), None, None) => Ok(Access::TOnline { address, suffix }),
        (Some("2"), None, Some(filter), version) => Ok(Access::Tcp {
            address,
            filter,
            version: version.as_deref().map(number).transpose()?,
        }),
        (Some("3"), None, None, None) => Ok(Access::Https(address)),
        _ => Err(Error::Invalid("communication parameters")),
    }
}

impl Serialize for Hikom4 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(ser::Error::custom)?;
        let mut bank = vec![element(self.bank.country)];
        bank.extend(self.bank.code.as_ref().map(element));
        let mut groups = vec![Group(bank), Group(vec![element(self.language)])];
        groups.extend(self.access.iter().map(access_group));
        Body(groups).serialize(s)
    }
}

impl<'de> Deserialize<'de> for Hikom4 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let body = Body::deserialize(d)?;
        if !(3..=11).contains(&body.0.len()) {
            return Err(de::Error::custom("communication group count"));
        }
        let mut groups = body.0.into_iter();
        let [country, code] =
            slots(groups.next().expect("checked group count")).map_err(de::Error::custom)?;
        let country = country
            .ok_or_else(|| de::Error::custom("missing country"))?
            .parse()
            .map_err(de::Error::custom)?;
        let [language] =
            slots(groups.next().expect("checked group count")).map_err(de::Error::custom)?;
        let language = number(&language.ok_or_else(|| de::Error::custom("missing language"))?)
            .map_err(de::Error::custom)?;
        let access = groups
            .map(read_access)
            .collect::<Result<_, _>>()
            .map_err(de::Error::custom)?;
        let value = Self {
            bank: BankId { country, code },
            language,
            access,
        };
        value.validate().map_err(de::Error::custom)?;
        Ok(value)
    }
}
