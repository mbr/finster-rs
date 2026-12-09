//! Maps archived TAN fields to positional serde values.

use jiff::civil::DateTime;
use sec::Secret;

use super::{Account, SecurityError};
use crate::{
    serde::value::{Element, Group},
    wire::writer::WireText,
};

/// Maps one possibly absent layout field.
pub(crate) trait BodySlot: Sized {
    /// Decodes the field, including absent trailing groups.
    fn from_group(group: Option<Group>, max: usize) -> Result<Self, SecurityError>;
    /// Encodes the field or its empty placeholder.
    fn to_group(&self, max: usize) -> Result<Group, SecurityError>;
}

/// Maps a populated field after resolving positional omissions.
pub(crate) trait Populated: Sized {
    /// Reads a populated group.
    fn decode(group: Group, max: usize) -> Result<Self, SecurityError>;
    /// Builds a populated group.
    fn encode(&self, max: usize) -> Result<Group, SecurityError>;
}

impl<T: Populated> BodySlot for Option<T> {
    fn from_group(group: Option<Group>, max: usize) -> Result<Self, SecurityError> {
        group
            .filter(|g| !g.0.is_empty())
            .map(|g| T::decode(g, max))
            .transpose()
    }
    fn to_group(&self, max: usize) -> Result<Group, SecurityError> {
        self.as_ref()
            .map_or_else(|| Ok(Group(vec![])), |v| v.encode(max))
    }
}

/// Extracts a scalar and rejects any extra elements.
fn scalar(group: Group) -> Result<Element, SecurityError> {
    let [value]: [_; 1] = group
        .0
        .try_into()
        .map_err(|_| SecurityError::Field("TAN scalar"))?;
    Ok(value)
}

/// Checks the unescaped Latin-1 text before accepting or emitting it.
fn check_text(value: &str, max: usize) -> Result<(), SecurityError> {
    if value.trim_matches(' ') != value {
        return Err(SecurityError::Field("TAN text"));
    }
    WireText::an_required(value, max, "TAN text")?;
    Ok(())
}

/// Extracts text without treating binary or omitted elements as strings.
fn string(elem: Element, max: usize) -> Result<String, SecurityError> {
    let Element::Text(s) = elem else {
        return Err(SecurityError::Field("TAN text"));
    };
    check_text(&s, max)?;
    Ok(s)
}

impl Populated for Secret<String> {
    fn decode(group: Group, max: usize) -> Result<Self, SecurityError> {
        Ok(Secret::new(string(scalar(group)?, max)?))
    }
    fn encode(&self, max: usize) -> Result<Group, SecurityError> {
        check_text(self.reveal(), max)?;
        Ok(Group(vec![Element::Text(self.reveal().clone())]))
    }
}

impl Populated for Secret<Vec<u8>> {
    fn decode(group: Group, max: usize) -> Result<Self, SecurityError> {
        match scalar(group)? {
            Element::Binary(bytes) if (1..=max).contains(&bytes.len()) => Ok(Secret::new(bytes)),
            _ => Err(SecurityError::Field("TAN binary")),
        }
    }
    fn encode(&self, max: usize) -> Result<Group, SecurityError> {
        if !(1..=max).contains(&self.reveal().len()) {
            return Err(SecurityError::Field("TAN binary"));
        }
        Ok(Group(vec![Element::Binary(self.reveal().clone())]))
    }
}

impl Populated for bool {
    fn decode(group: Group, _: usize) -> Result<Self, SecurityError> {
        match string(scalar(group)?, 1)?.as_str() {
            "J" => Ok(true),
            "N" => Ok(false),
            _ => Err(SecurityError::Field("TAN flag")),
        }
    }
    fn encode(&self, _: usize) -> Result<Group, SecurityError> {
        Ok(Group(vec![Element::Text(
            if *self { "J" } else { "N" }.into(),
        )]))
    }
}

impl Populated for u16 {
    fn decode(group: Group, max: usize) -> Result<Self, SecurityError> {
        let s = string(scalar(group)?, max)?;
        if (s.starts_with('0') && s.len() > 1) || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(SecurityError::Field("TAN number"));
        }
        s.parse().map_err(|_| SecurityError::Field("TAN number"))
    }
    fn encode(&self, max: usize) -> Result<Group, SecurityError> {
        let value = self.to_string();
        check_text(&value, max)?;
        Ok(Group(vec![Element::Text(value)]))
    }
}

/// Decodes one nullable challenge parameter.
fn optional(elem: Element, max: usize) -> Result<Option<Secret<String>>, SecurityError> {
    match elem {
        Element::Omitted => Ok(None),
        elem => string(elem, max).map(|s| Some(Secret::new(s))),
    }
}

impl Populated for Account {
    fn decode(group: Group, _: usize) -> Result<Self, SecurityError> {
        Account::from_group(&group)
    }
    fn encode(&self, _: usize) -> Result<Group, SecurityError> {
        for field in [
            &self.iban,
            &self.bic,
            &self.account,
            &self.subaccount,
            &self.country,
            &self.bank,
        ]
        .into_iter()
        .flatten()
        {
            if field.reveal().trim_matches(' ') != field.reveal() {
                return Err(SecurityError::Field("kti"));
            }
        }
        self.to_group()
    }
}

impl Populated for DateTime {
    fn decode(group: Group, _: usize) -> Result<Self, SecurityError> {
        let err = SecurityError::Field("challenge expiry");
        let [date, time]: [_; 2] = group.0.try_into().map_err(|_| err)?;
        let date = string(date, 8)?;
        let time = string(time, 6)?;
        if date.len() != 8
            || time.len() != 6
            || !date.bytes().chain(time.bytes()).all(|b| b.is_ascii_digit())
            || &time[4..] > "59"
        {
            return Err(err);
        }
        Self::strptime("%Y%m%d%H%M%S", format!("{date}{time}")).map_err(|_| err)
    }
    fn encode(&self, _: usize) -> Result<Group, SecurityError> {
        if self.year() < 0 || self.subsec_nanosecond() != 0 {
            return Err(SecurityError::Field("challenge expiry"));
        }
        Ok(Group(vec![
            Element::Text(self.strftime("%Y%m%d").to_string()),
            Element::Text(self.strftime("%H%M%S").to_string()),
        ]))
    }
}

impl BodySlot for Vec<Option<Secret<String>>> {
    fn from_group(group: Option<Group>, max: usize) -> Result<Self, SecurityError> {
        let Some(Group(elements)) = group else {
            return Ok(Vec::new());
        };
        if elements.len() > 9
            || (!elements.is_empty() && elements.iter().all(|e| matches!(e, Element::Omitted)))
        {
            return Err(SecurityError::Field("challenge parameters"));
        }
        elements
            .into_iter()
            .map(|elem| optional(elem, max))
            .collect()
    }
    fn to_group(&self, max: usize) -> Result<Group, SecurityError> {
        if self.len() > 9 || (!self.is_empty() && self.iter().all(Option::is_none)) {
            return Err(SecurityError::Field("challenge parameters"));
        }
        let end = self.iter().rposition(Option::is_some).map_or(0, |i| i + 1);
        self[..end]
            .iter()
            .map(|field| match field {
                Some(field) => {
                    check_text(field.reveal(), max)?;
                    Ok(Element::Text(field.reveal().clone()))
                }
                None => Ok(Element::Omitted),
            })
            .collect::<Result<_, _>>()
            .map(Group)
    }
}
