//! Converts shared security header fields to and from physical element groups.

use jiff::civil::{Date, Time};
use sec::Secret;

use super::{
    fields::{Certificate, Identification, KeyName, KeyType, SecurityProfile, Timestamp},
    values::{binary, bytes, num, number, string, text},
};
use crate::{
    field::BankId,
    serde::{
        Error,
        value::{Element, Group},
    },
};

impl TryFrom<&SecurityProfile> for Group {
    type Error = Error;

    fn try_from(profile: &SecurityProfile) -> Result<Self, Error> {
        if profile.method.trim_matches(' ') != profile.method
            || profile.method.chars().count() != 3
            || profile.version > 999
        {
            return Err(Error::Invalid("security profile"));
        }
        Ok(Group(vec![text(&profile.method, 3)?, num(profile.version)]))
    }
}

impl TryFrom<Group> for SecurityProfile {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let [method, version] = group.0.as_slice() else {
            return Err(Error::Invalid("security profile"));
        };
        let method = string(method, 3)?;
        if method.chars().count() != 3 {
            return Err(Error::Invalid("profile method"));
        }
        Ok(Self {
            method: method.to_owned(),
            version: number(version, 3)?,
        })
    }
}

/// Reads a discriminator followed by up to two optional slots.
fn qualified(group: &Group) -> Result<(u32, Option<&Element>, Option<&Element>), Error> {
    let [code, tail @ ..] = group.0.as_slice() else {
        return Err(Error::Invalid("missing security field"));
    };
    if tail.len() > 2 {
        return Err(Error::Invalid("extra security field"));
    }
    let slot = |i: usize| tail.get(i).filter(|v| !matches!(v, Element::Omitted));
    Ok((number(code, 1)?, slot(0), slot(1)))
}

impl TryFrom<&Identification> for Group {
    type Error = Error;

    fn try_from(id: &Identification) -> Result<Self, Error> {
        if !matches!(id.party, 1 | 2) {
            return Err(Error::Invalid("security party"));
        }
        let mut elements = vec![num(id.party)];
        if let Some(cid) = &id.cid {
            elements.push(bytes(cid.reveal(), 256)?);
        } else if id.system_id.is_some() {
            elements.push(Element::Omitted);
        }
        if let Some(system_id) = &id.system_id {
            elements.push(text(system_id.reveal(), 30)?);
        }
        Ok(Group(elements))
    }
}

impl TryFrom<Group> for Identification {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let (party, cid, system_id) = qualified(&group)?;
        if !matches!(party, 1 | 2) {
            return Err(Error::Invalid("security party"));
        }
        Ok(Self {
            party,
            cid: cid
                .map(|e| binary(e, 256).map(|v| Secret::new(v.to_vec())))
                .transpose()?,
            system_id: system_id
                .map(|e| string(e, 30).map(|v| Secret::new(v.to_owned())))
                .transpose()?,
        })
    }
}

impl TryFrom<&Timestamp> for Group {
    type Error = Error;

    fn try_from(stamp: &Timestamp) -> Result<Self, Error> {
        if !matches!(stamp.kind, 1 | 6)
            || stamp.date.is_some_and(|d| d.year() < 0)
            || stamp
                .time
                .is_some_and(|t| stamp.date.is_none() || t.subsec_nanosecond() != 0)
        {
            return Err(Error::Invalid("security timestamp"));
        }
        let mut elements = vec![num(stamp.kind)];
        if let Some(date) = stamp.date {
            elements.push(Element::Text(date.strftime("%Y%m%d").to_string()));
        }
        if let Some(time) = stamp.time {
            elements.push(Element::Text(time.strftime("%H%M%S").to_string()));
        }
        Ok(Group(elements))
    }
}

/// Reads fixed-width decimal text without discarding leading zeroes.
fn digits(element: &Element, width: usize) -> Result<&str, Error> {
    let s = string(element, width)?;
    if s.len() != width || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Invalid("timestamp digits"));
    }
    Ok(s)
}

impl TryFrom<Group> for Timestamp {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let (kind, date, time) = qualified(&group)?;
        if !matches!(kind, 1 | 6) || (date.is_none() && time.is_some()) {
            return Err(Error::Invalid("security timestamp"));
        }
        let date = date
            .map(|e| Date::strptime("%Y%m%d", digits(e, 8)?).map_err(|_| Error::Invalid("date")))
            .transpose()?;
        let time = time
            .map(|e| {
                let s = digits(e, 6)?;
                if &s[4..] > "59" {
                    return Err(Error::Invalid("time"));
                }
                Time::strptime("%H%M%S", s).map_err(|_| Error::Invalid("time"))
            })
            .transpose()?;
        Ok(Self { kind, date, time })
    }
}

impl TryFrom<&KeyName> for Group {
    type Error = Error;

    fn try_from(key: &KeyName) -> Result<Self, Error> {
        key.bank
            .validate_german_blz()
            .map_err(|_| Error::Invalid("bank identifier"))?;
        if key.key_num > 999 || key.key_version > 999 {
            return Err(Error::Invalid("key number or version"));
        }
        let kind = match key.key_type {
            KeyType::DigitalSignature => "D",
            KeyType::Signature => "S",
            KeyType::Encryption => "V",
        };
        Ok(Group(vec![
            Element::Text(key.bank.country.as_str().to_owned()),
            match &key.bank.code {
                Some(code) => text(code, 30)?,
                None => Element::Omitted,
            },
            text(key.user_id.reveal(), 30)?,
            Element::Text(kind.to_owned()),
            num(key.key_num),
            num(key.key_version),
        ]))
    }
}

impl TryFrom<Group> for KeyName {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let [country, code, owner, kind, n, version] = group.0.as_slice() else {
            return Err(Error::Invalid("key name"));
        };
        let bank = BankId {
            country: string(country, 3)?
                .parse()
                .map_err(|_| Error::Invalid("bank identifier"))?,
            code: match code {
                Element::Omitted => None,
                e => Some(string(e, 30)?.to_owned()),
            },
        };
        bank.validate_german_blz()
            .map_err(|_| Error::Invalid("bank identifier"))?;
        let key_type = match string(kind, 1)? {
            "D" => KeyType::DigitalSignature,
            "S" => KeyType::Signature,
            "V" => KeyType::Encryption,
            _ => return Err(Error::Invalid("key type")),
        };
        Ok(Self {
            bank,
            user_id: Secret::new(string(owner, 30)?.to_owned()),
            key_type,
            key_num: number(n, 3)?,
            key_version: number(version, 3)?,
        })
    }
}

impl TryFrom<&Certificate> for Group {
    type Error = Error;

    fn try_from(cert: &Certificate) -> Result<Self, Error> {
        if !(1..=3).contains(&cert.kind) {
            return Err(Error::Invalid("certificate type"));
        }
        Ok(Group(vec![
            num(cert.kind),
            bytes(cert.content.reveal(), 4096)?,
        ]))
    }
}

impl TryFrom<Group> for Certificate {
    type Error = Error;

    fn try_from(group: Group) -> Result<Self, Error> {
        let [kind, content] = group.0.as_slice() else {
            return Err(Error::Invalid("certificate"));
        };
        let kind = number(kind, 1)?;
        if !(1..=3).contains(&kind) {
            return Err(Error::Invalid("certificate type"));
        }
        Ok(Self {
            kind,
            content: Secret::new(binary(content, 4096)?.to_vec()),
        })
    }
}
