//! Maps push payloads to physical groups without passing through wire bytes.

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
use sec::Secret;

use super::Product;
use crate::{
    field::extensions::{Bpd, Expiry},
    segments::{
        hi::{Hiprbs1, Hipua1, Hipur1, Hipurs1},
        hk::{Hkpua1, Hkpur1},
    },
    serde::value::{Body, Element, Group},
    wire::writer::{WireText, WriteError},
};

/// Maps a typed payload to its positional schema in both directions.
trait PushBody: Sized {
    /// Constructs the physical groups for serialization.
    fn groups(&self) -> Result<Vec<Group>, WriteError>;
    /// Validates and reads physical groups in wire order.
    fn read_groups(groups: &[Group]) -> Result<Self, WriteError>;
}

/// Bridges physical body schemas to the public Serde traits.
macro_rules! body_codec {
    ($($ty:ty),+) => {$(
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer:S) -> Result<S::Ok,S::Error> {
                Body(self.groups().map_err(ser::Error::custom)?).serialize(serializer)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer:D) -> Result<Self,D::Error> {
                Self::read_groups(&Body::deserialize(deserializer)?.0).map_err(de::Error::custom)
            }
        }
    )+};
}
body_codec!(Hkpur1, Hipur1, Hkpua1, Hipua1);

/// Reports a malformed physical layout without including its contents.
const SHAPE: WriteError = WriteError::InvalidField("push group shape");

/// Constructs a scalar group from canonical text.
fn group(text: impl Into<String>) -> Group {
    Group(vec![Element::Text(text.into())])
}

/// Validates the repertoire and bound before normalizing outbound padding.
fn bounded(text: &str, max: usize) -> Result<Group, WriteError> {
    WireText::an_required(text, max, "push text")?;
    Ok(group(text.trim_matches(' ')))
}

/// Preserves an absent scalar as an empty group.
fn optional(text: Option<&str>, max: usize) -> Result<Group, WriteError> {
    Ok(text
        .map(|s| bounded(s, max))
        .transpose()?
        .unwrap_or_default())
}

/// Reads unpadded text without treating binary elements as strings.
fn element(value: &Element) -> Result<&str, WriteError> {
    match value {
        Element::Text(s) if !s.is_empty() && s.trim_matches(' ') == s => Ok(s),
        _ => Err(SHAPE),
    }
}

/// Reads a scalar with an optional wire slot and a field-specific bound.
fn opt(slot: &Group, max: usize) -> Result<Option<&str>, WriteError> {
    match slot.0.as_slice() {
        [] => Ok(None),
        [value] => {
            let s = element(value)?;
            WireText::an_required(s, max, "push text")?;
            Ok(Some(s))
        }
        _ => Err(SHAPE),
    }
}

/// Requires a single bounded text element.
fn required(g: &Group, max: usize) -> Result<&str, WriteError> {
    opt(g, max)?.ok_or(SHAPE)
}

impl PushBody for Product {
    fn groups(&self) -> Result<Vec<Group>, WriteError> {
        Ok(vec![
            bounded(&self.name, 25)?,
            bounded(&self.version, 5)?,
            bounded(&self.manufacturer, 35)?,
            bounded(&self.system_name, 32)?,
        ])
    }
    fn read_groups(groups: &[Group]) -> Result<Self, WriteError> {
        let [n, v, m, s] = groups else {
            return Err(SHAPE);
        };
        Ok(Self {
            name: required(n, 25)?.into(),
            version: required(v, 5)?.into(),
            manufacturer: required(m, 35)?.into(),
            system_name: required(s, 32)?.into(),
        })
    }
}

/// Validates a service code (including `INFO`, excluding automatic `HKTAN`).
fn service(code: &str) -> Result<(), WriteError> {
    if code.trim_matches(' ') == "HKTAN" {
        return Err(WriteError::InvalidField("automatic push service"));
    }
    WireText::an_required(code, 5, "push service")?;
    Ok(())
}

/// Checks the common repetition bound for registered services.
fn count(services: &[String], min: usize) -> Result<(), WriteError> {
    if (min..=99).contains(&services.len()) {
        Ok(())
    } else {
        Err(WriteError::InvalidField("service count"))
    }
}

/// Checks service bounds before converting repeated codes to text elements.
fn codes(
    services: &[String],
    min: usize,
) -> Result<impl Iterator<Item = Element> + '_, WriteError> {
    count(services, min)?;
    for code in services {
        service(code)?;
    }
    Ok(services
        .iter()
        .map(|s| Element::Text(s.trim_matches(' ').into())))
}

/// Appends repeated services as separate scalar groups.
fn with_services(
    mut groups: Vec<Group>,
    services: &[String],
    min: usize,
) -> Result<Vec<Group>, WriteError> {
    groups.extend(codes(services, min)?.map(|e| Group(vec![e])));
    Ok(groups)
}

/// Reads either repetition layout, allowing only contiguous omitted tails.
fn services<'a>(
    slots: impl ExactSizeIterator<Item = Result<Option<&'a str>, WriteError>>,
    min: usize,
) -> Result<Vec<String>, WriteError> {
    if slots.len() > 99 {
        return Err(SHAPE);
    }
    let mut list = Vec::new();
    for (i, s) in slots.enumerate() {
        if let Some(s) = s? {
            if i != list.len() {
                return Err(SHAPE);
            }
            service(s)?;
            list.push(s.into());
        }
    }
    count(&list, min)?;
    Ok(list)
}

/// Reads services that repeat across groups rather than within one group.
fn service_groups(groups: &[Group], min: usize) -> Result<Vec<String>, WriteError> {
    services(groups.iter().map(|g| opt(g, 5)), min)
}

impl PushBody for Hkpur1 {
    fn groups(&self) -> Result<Vec<Group>, WriteError> {
        with_services(self.product.groups()?, &self.services, 1)
    }
    fn read_groups(groups: &[Group]) -> Result<Self, WriteError> {
        let (prefix, tail) = groups.split_at_checked(4).ok_or(SHAPE)?;
        Ok(Self {
            product: Product::read_groups(prefix)?,
            services: service_groups(tail, 1)?,
        })
    }
}

impl PushBody for Hipur1 {
    fn groups(&self) -> Result<Vec<Group>, WriteError> {
        with_services(
            vec![
                bounded(self.token.reveal(), 80)?,
                self.expiry
                    .map(Expiry::to_group)
                    .transpose()?
                    .unwrap_or_default(),
            ],
            &self.services,
            1,
        )
    }
    fn read_groups(groups: &[Group]) -> Result<Self, WriteError> {
        let [token, expiry, tail @ ..] = groups else {
            return Err(SHAPE);
        };
        Ok(Self {
            token: Secret::new(required(token, 80)?.into()),
            expiry: (!expiry.0.is_empty())
                .then(|| Expiry::from_group(expiry))
                .transpose()?,
            services: service_groups(tail, 1)?,
        })
    }
}

impl PushBody for Hipua1 {
    fn groups(&self) -> Result<Vec<Group>, WriteError> {
        match self {
            Self::Deregistered => Ok(Vec::new()),
            Self::Registered(v) => v.groups(),
        }
    }
    fn read_groups(groups: &[Group]) -> Result<Self, WriteError> {
        if groups.len() <= 101 && groups.iter().all(|g| g.0.is_empty()) {
            Ok(Self::Deregistered)
        } else {
            Hipur1::read_groups(groups).map(Self::Registered)
        }
    }
}

impl PushBody for Hkpua1 {
    fn groups(&self) -> Result<Vec<Group>, WriteError> {
        with_services(
            vec![
                bounded(self.token.reveal(), 80)?,
                optional(self.name.as_deref(), 25)?,
                optional(self.version.as_deref(), 5)?,
                optional(self.manufacturer.as_deref(), 35)?,
                bounded(&self.system_name, 32)?,
            ],
            &self.services,
            0,
        )
    }
    fn read_groups(groups: &[Group]) -> Result<Self, WriteError> {
        let [t, n, v, m, s, tail @ ..] = groups else {
            return Err(SHAPE);
        };
        Ok(Self {
            token: Secret::new(required(t, 80)?.into()),
            name: opt(n, 25)?.map(String::from),
            version: opt(v, 5)?.map(String::from),
            manufacturer: opt(m, 35)?.map(String::from),
            system_name: required(s, 32)?.into(),
            services: service_groups(tail, 0)?,
        })
    }
}

/// Checks the transport scheme and presence of an authority without resolving it.
fn endpoint(url: &str) -> Result<(), WriteError> {
    WireText::an_required(url, 256, "push URL")?;
    let (scheme, address) = url
        .trim_matches(' ')
        .split_once("://")
        .ok_or(WriteError::InvalidField("push URL"))?;
    if !(scheme.eq_ignore_ascii_case("wss") || scheme.eq_ignore_ascii_case("https"))
        || address
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default()
            .is_empty()
        || address.contains(' ')
    {
        return Err(WriteError::InvalidField("push URL"));
    }
    Ok(())
}

/// Reads the canonical one- or two-digit delay in seconds.
fn polling_delay(s: &str) -> Result<u8, WriteError> {
    match s.as_bytes() {
        [a @ b'1'..=b'9'] => Ok(a - b'0'),
        [a @ b'1'..=b'9', b @ b'0'..=b'9'] => Ok((a - b'0') * 10 + (b - b'0')),
        _ => Err(WriteError::InvalidField("polling delay")),
    }
}

/// Maps a boolean to canonical FinTS text.
fn jn(value: bool) -> &'static str {
    if value { "J" } else { "N" }
}

impl From<Hiprbs1> for Bpd<bool> {
    fn from(v: Hiprbs1) -> Self {
        Self::new(v.job, v.allow_max_entries)
    }
}
impl TryFrom<Bpd<bool>> for Hiprbs1 {
    type Error = WriteError;
    fn try_from(v: Bpd<bool>) -> Result<Self, WriteError> {
        Ok(Self {
            job: v.job()?,
            allow_max_entries: v.params,
        })
    }
}

impl Hipurs1 {
    /// Collects the fixed parameters and their repeated service tail.
    fn parameters(&self) -> Result<Group, WriteError> {
        endpoint(&self.websocket_url)?;
        if !(1..=99).contains(&self.polling_delay) {
            return Err(SHAPE);
        }
        let mut params = vec![
            Element::Text(self.websocket_url.trim_matches(' ').into()),
            Element::Text(self.polling_delay.to_string()),
            Element::Text(jn(self.use_user_id).into()),
        ];
        params.extend(codes(&self.services, 0)?);
        Ok(Group(params))
    }
}
impl Serialize for Hipurs1 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Bpd::new(self.job, self.parameters().map_err(ser::Error::custom)?).serialize(s)
    }
}
impl TryFrom<Bpd<Group>> for Hipurs1 {
    type Error = WriteError;
    fn try_from(v: Bpd<Group>) -> Result<Self, WriteError> {
        let job = v.job()?;
        let [url, n, flag, tail @ ..] = v.params.0.as_slice() else {
            return Err(SHAPE);
        };
        let url = element(url)?;
        endpoint(url)?;
        Ok(Self {
            job,
            websocket_url: url.into(),
            polling_delay: polling_delay(element(n)?)?,
            use_user_id: match element(flag)? {
                "J" => true,
                "N" => false,
                _ => return Err(WriteError::InvalidField("push flag")),
            },
            services: services(
                tail.iter().map(|e| {
                    if matches!(e, Element::Omitted) {
                        Ok(None)
                    } else {
                        element(e).map(Some)
                    }
                }),
                0,
            )?,
        })
    }
}
