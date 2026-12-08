//! Bank responses to legacy two-step TAN requests (PIN/TAN E.1).

use jiff::civil::DateTime;
use sec::Secret;

use super::{
    Element, Group, binary_group, parse_groups, process, scalar_binary, scalar_text, text_group,
};
use crate::{
    security::SecurityError,
    wire::{MAX_BINARY_LENGTH, ParsedSegment, writer::WireText},
};

/// Challenge or acknowledgment returned by the bank.
///
/// Checking echoed request data and requirements derived from the bank's
/// method parameters requires dialog context.
#[derive(Debug)]
pub struct Response {
    /// Negotiated segment version.
    pub version: u16,
    /// TAN step being answered.
    pub process: u16,
    /// Echo of the customer's order hash.
    pub order_hash: Option<Secret<Vec<u8>>>,
    /// Reference for subsequent steps.
    pub order_reference: Option<Secret<String>>,
    /// Display text as supplied by the bank, including any markup.
    pub challenge: Option<Secret<String>>,
    /// Additional opaque challenge for a coupled reader.
    pub hhd_uc: Option<Secret<Vec<u8>>>,
    /// Challenge expiry in bank-local time.
    pub expires: Option<DateTime>,
    /// Designated TAN list.
    pub list_number: Option<Secret<String>>,
    /// Additional TAN information in a version-one response.
    pub additional_info: Option<Secret<String>>,
    /// Bank confirmation code.
    pub ben: Option<Secret<String>>,
    /// Designated TAN medium.
    pub medium: Option<Secret<String>>,
}

/// Returns the challenge width defined for the negotiated layout.
fn challenge_limit(version: u16) -> Result<usize, SecurityError> {
    match version {
        1 => Ok(256),
        2 | 3 => Ok(999),
        4 | 5 => Ok(2048),
        _ => Err(SecurityError::Unsupported),
    }
}

/// Reads the paired date and time without normalizing malformed components.
fn expiry(group: &[Element]) -> Result<Option<DateTime>, SecurityError> {
    let error = SecurityError::Field("challenge expiry");
    let (date, time) = match group {
        [] => return Ok(None),
        [Element::Text(d), Element::Text(t)] => (d.reveal(), t.reveal()),
        _ => return Err(error),
    };
    if date.len() != 8
        || time.len() != 6
        || !date.bytes().chain(time.bytes()).all(|b| b.is_ascii_digit())
        || &time[4..] > "59"
    {
        return Err(error);
    }
    DateTime::strptime("%Y%m%d%H%M%S", format!("{date}{time}"))
        .map(Some)
        .map_err(|_| error)
}

impl Response {
    /// Decodes the fields for the negotiated response layout.
    pub(super) fn decode(s: &ParsedSegment) -> Result<Self, SecurityError> {
        if s.seg_type() != "HITAN" {
            return Err(SecurityError::Unsupported);
        }
        let version = s.version();
        let limit = challenge_limit(version)?;
        let expiry_idx = if version >= 4 { 5 } else { 4 };
        let mut g = parse_groups(s, expiry_idx + 3 + usize::from(version >= 3))?;
        let hhd_uc = if version >= 4 {
            match g
                .get_mut(4)
                .map(std::mem::take)
                .unwrap_or_default()
                .into_iter()
                .next()
            {
                None => None,
                Some(Element::Binary(data)) => Some(data),
                Some(_) => return Err(SecurityError::Field("HHD_UC")),
            }
        } else {
            None
        };
        let info = scalar_text(&g, expiry_idx + 2, 99)?;
        let (additional_info, ben) = if version == 1 {
            (info, None)
        } else {
            (None, info)
        };
        let response = Self {
            version,
            process: process(&g)?,
            order_hash: scalar_binary(&g, 1, 256)?,
            order_reference: scalar_text(&g, 2, 35)?,
            challenge: scalar_text(&g, 3, limit)?,
            hhd_uc,
            expires: expiry(g.get(expiry_idx).map_or(&[], Vec::as_slice))?,
            list_number: scalar_text(&g, expiry_idx + 1, 20)?,
            additional_info,
            ben,
            medium: scalar_text(&g, expiry_idx + 3, 32)?,
        };
        response.validate()?;
        Ok(response)
    }

    /// Checks the context-independent version and process dependencies.
    fn validate(&self) -> Result<(), SecurityError> {
        if !(1..=4).contains(&self.process)
            || (self.process != 1 && (self.order_hash.is_some() || self.order_reference.is_none()))
            || (self.challenge.is_none() && (self.process != 2 || self.hhd_uc.is_some()))
            || (self.version < 4 && self.hhd_uc.is_some())
            || (self.version < 3 && self.medium.is_some())
            || ((self.version != 1 || self.process != 1) && self.additional_info.is_some())
            || ((self.version == 1 || self.process != 2) && self.ben.is_some())
        {
            return Err(SecurityError::Field("HITAN process fields"));
        }
        Ok(())
    }

    /// Encodes the response without dropping fields unsupported by its layout.
    pub(super) fn body(&self) -> Result<Vec<Group>, SecurityError> {
        let limit = challenge_limit(self.version)?;
        self.validate()?;
        let info = if self.version == 1 {
            &self.additional_info
        } else {
            &self.ben
        };
        for (field, max) in [
            (&self.order_reference, 35),
            (&self.challenge, limit),
            (&self.list_number, 20),
            (info, 99),
            (&self.medium, 32),
        ] {
            if let Some(value) = field {
                let text = value.reveal();
                if text.trim_matches(' ') != text {
                    return Err(SecurityError::Field("HITAN text"));
                }
                WireText::an_required(text, max, "HITAN text")?;
            }
        }
        for (field, max) in [(&self.order_hash, 256), (&self.hhd_uc, MAX_BINARY_LENGTH)] {
            if field
                .as_ref()
                .is_some_and(|v| !(1..=max).contains(&v.reveal().len()))
            {
                return Err(SecurityError::Field("HITAN binary"));
            }
        }
        let mut g = vec![
            vec![Element::Text(Secret::new(self.process.to_string()))],
            binary_group(&self.order_hash),
            text_group(&self.order_reference),
            text_group(&self.challenge),
        ];
        if self.version >= 4 {
            g.push(binary_group(&self.hhd_uc));
        }
        g.push(match self.expires {
            None => Vec::new(),
            Some(dt) if dt.year() >= 0 && dt.subsec_nanosecond() == 0 => vec![
                Element::Text(Secret::new(dt.strftime("%Y%m%d").to_string())),
                Element::Text(Secret::new(dt.strftime("%H%M%S").to_string())),
            ],
            Some(_) => return Err(SecurityError::Field("challenge expiry")),
        });
        g.push(text_group(&self.list_number));
        g.push(text_group(info));
        if self.version >= 3 {
            g.push(text_group(&self.medium));
        }
        Ok(g)
    }
}
