//! Reports one TAN list under HBCI 2.2 PIN/TAN VI.6.2.4.

use ::serde::{Serialize, Serializer, ser};
use jiff::civil::{Date, Time};
use sec::Secret;

use super::Ditaz1;
use crate::{
    field::schema::layouts::{
        FixedField, RowHiapn1Auftragsreferenz as An35, RowHiazk2GueltigAb as Dat,
        RowHikau1UhrzeitDerErstellung as Tim,
    },
    serde::value::{Body, Element, Group},
};

impl Serialize for Ditaz1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.body()
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }
}

/// Identifies the list's role or availability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListStatus {
    /// Currently active list.
    Active,
    /// Blocked list.
    Blocked,
    /// Previous list.
    Previous,
}

/// Describes one TAN, with optional details only when consumed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TanInfo {
    /// Single-digit consumption reason; zero denotes an unused TAN.
    pub reason: u8,
    /// Plaintext TAN if disclosed by the bank.
    pub tan: Option<Secret<String>>,
    /// Local consumption date.
    pub date: Option<Date>,
    /// Local consumption time, to whole seconds.
    pub time: Option<Time>,
}

/// Moves an optional text slot out of the physical group.
fn slot(element: Option<Element>) -> Result<Option<String>, &'static str> {
    match element {
        None | Some(Element::Omitted) => Ok(None),
        Some(Element::Text(s)) => Ok(Some(s)),
        Some(Element::Binary(_)) => Err("unexpected binary TAN list field"),
    }
}

/// Reads scalar metadata without accepting composite groups.
fn scalar(group: Option<Group>) -> Result<Option<String>, &'static str> {
    let mut fields = group.unwrap_or_default().0.into_iter();
    let s = slot(fields.next())?;
    if fields.len() != 0 {
        return Err("expected scalar metadata");
    }
    Ok(s)
}

/// Reads an optional field with its schema's repertoire and width checks.
fn read<F: FixedField<Wire = String>>(s: Option<String>) -> Result<Option<F::Item>, &'static str> {
    s.map(F::read)
        .transpose()
        .map_err(|_| "invalid TAN list field")
}

impl TanInfo {
    /// Enforces the condition shared by all three consumption details.
    fn validate(&self) -> Result<(), &'static str> {
        if self.reason > 9
            || self.reason == 0
                && (self.tan.is_some() || self.date.is_some() || self.time.is_some())
        {
            return Err("invalid TAN consumption details");
        }
        Ok(())
    }

    /// Reads the four positions of the extension's TAN information group.
    fn decode(group: Group) -> Result<Self, &'static str> {
        let mut fields = group.0.into_iter();
        let reason = slot(fields.next())?.ok_or("missing consumption reason")?;
        let [digit @ b'0'..=b'9'] = reason.as_bytes() else {
            return Err("invalid consumption reason");
        };
        let result = Self {
            reason: digit - b'0',
            tan: read::<An35>(slot(fields.next())?)?.map(Secret::new),
            date: read::<Dat>(slot(fields.next())?)?,
            time: read::<Tim>(slot(fields.next())?)?,
        };
        if fields.len() != 0 {
            return Err("extra TAN information field");
        }
        result.validate()?;
        Ok(result)
    }

    /// Preserves interior gaps and elides only trailing omissions.
    fn encode(&self) -> Result<Group, &'static str> {
        self.validate()?;
        let mut fields = vec![
            Element::Text(self.reason.to_string()),
            write::<An35>(self.tan.as_ref().map(Secret::reveal))?,
            write::<Dat>(self.date.as_ref())?,
            write::<Tim>(self.time.as_ref())?,
        ];
        while fields.last() == Some(&Element::Omitted) {
            fields.pop();
        }
        Ok(Group(fields))
    }
}

impl TryFrom<Body> for Ditaz1 {
    type Error = &'static str;

    fn try_from(body: Body) -> Result<Self, Self::Error> {
        let mut groups = body.0.into_iter();
        let status = match scalar(groups.next())?.as_deref() {
            Some("A") => ListStatus::Active,
            Some("S") => ListStatus::Blocked,
            Some("V") => ListStatus::Previous,
            _ => return Err("invalid TAN list status"),
        };
        let number = scalar(groups.next())?.ok_or("missing TAN list number")?;
        if number.len() > 8
            || number.len() > 1 && number.starts_with('0')
            || !number.bytes().all(|b| b.is_ascii_digit())
        {
            return Err("invalid TAN list number");
        }
        let list_number = number.parse().map_err(|_| "invalid TAN list number")?;
        let created = read::<Dat>(scalar(groups.next())?)?;
        if groups.len() > 999 {
            return Err("too many TAN records");
        }
        Ok(Self {
            status,
            list_number,
            created,
            records: groups.map(TanInfo::decode).collect::<Result<_, _>>()?,
        })
    }
}

/// Formats a checked optional text position.
fn write<F: FixedField<Wire = String>>(v: Option<&F::Item>) -> Result<Element, &'static str> {
    v.map(F::write)
        .transpose()
        .map(|s| s.map_or(Element::Omitted, Element::Text))
        .map_err(|_| "invalid TAN list field")
}

impl Ditaz1 {
    /// Builds the metadata prefix followed by individual TAN groups.
    fn body(&self) -> Result<Body, &'static str> {
        if self.list_number > 99_999_999 || self.records.len() > 999 {
            return Err("invalid TAN list metadata");
        }
        let status = match self.status {
            ListStatus::Active => "A",
            ListStatus::Blocked => "S",
            ListStatus::Previous => "V",
        };
        let mut groups = vec![
            Group(vec![Element::Text(status.into())]),
            Group(vec![Element::Text(self.list_number.to_string())]),
        ];
        if self.created.is_some() || !self.records.is_empty() {
            groups.push(Group(vec![write::<Dat>(self.created.as_ref())?]));
        }
        for record in &self.records {
            groups.push(record.encode()?);
        }
        Ok(Body(groups))
    }
}
